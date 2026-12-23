//! The hub's one logging and telemetry setup ([`start`]), and the instruments every owner records
//! into ([`http_server`], [`mcp_tool`], [`http_client`], [`refused`]). Without an export no
//! instrument exists and each of those returns at once.

use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use opentelemetry::KeyValue;
use opentelemetry::metrics::{Counter, Histogram, Meter, MeterProvider};
use opentelemetry::trace::TracerProvider;
use opentelemetry_otlp::{WithExportConfig, WithHttpConfig};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::logs::SdkLoggerProvider;
use opentelemetry_sdk::metrics::{PeriodicReader, SdkMeterProvider};
use opentelemetry_sdk::trace::{Sampler, SdkTracerProvider};
use tracing_subscriber::Registry;
use tracing_subscriber::filter::{EnvFilter, Targets};
use tracing_subscriber::layer::{Layer, SubscriberExt};
use tracing_subscriber::util::SubscriberInitExt;

use super::model::{self, Export};
use crate::config::HubConfig;

/// How long one export may take.
pub const EXPORT_TIMEOUT: Duration = Duration::from_secs(10);
/// How often metrics are exported (OpenTelemetry's default).
pub const METRICS_EVERY: Duration = Duration::from_secs(60);
/// The name the hub's spans, metrics and logs are under (white-label: no product name).
pub const SCOPE: &str = "hub";

/// A layer of the hub's subscriber.
type Boxed = Box<dyn Layer<Registry> + Send + Sync>;

/// What [`start`] set up: the providers to flush and stop when the hub stops.
#[derive(Default)]
pub struct Observing {
    pub logs: Option<std::path::PathBuf>,
    tracer: Option<SdkTracerProvider>,
    meter: Option<SdkMeterProvider>,
    logger: Option<SdkLoggerProvider>,
    /// Why the JSON-lines file could not be opened, said once the log is up.
    pub no_file: Option<String>,
}

impl Observing {
    /// The meter, when exporting.
    pub fn meter(&self) -> Option<Meter> {
        self.meter.as_ref().map(|meter| meter.meter(SCOPE))
    }

    /// Whether anything is exported.
    pub fn exporting(&self) -> bool {
        self.tracer.is_some()
    }

    /// Send what is waiting and stop exporting.
    pub fn shutdown(self) {
        for result in [
            self.tracer.map(|provider| provider.shutdown()),
            self.meter.map(|provider| provider.shutdown()),
            self.logger.map(|provider| provider.shutdown()),
        ]
        .into_iter()
        .flatten()
        {
            if let Err(error) = result {
                tracing::warn!(target: "hub", %error, "telemetry export did not stop cleanly");
            }
        }
    }
}

/// The level `config` asks for: `log.level` (`DEVAGOTCHI_LOG` over it), else `info`.
fn level(config: &HubConfig) -> EnvFilter {
    devagotchi_diagnostics::logs::level(config.log.level.as_deref())
}

/// The hub's subscriber: its JSON-lines file under `state_dir`, its standard error, the store's
/// statement timings, and with `export` the OpenTelemetry layers, its providers set as the
/// process's own and the instruments made. Once per process.
pub fn start(
    config: &HubConfig,
    state_dir: &Path,
    export: Option<&Export>,
) -> Result<Observing, String> {
    let mut observing = Observing::default();
    let mut layers: Vec<Boxed> = Vec::new();
    let dir = devagotchi_diagnostics::logs::dir(state_dir);
    match devagotchi_diagnostics::logs::appender(&dir, "hub") {
        Ok(file) => {
            layers.push(Box::new(devagotchi_diagnostics::logs::layer_at(
                "hub",
                file,
                level(config),
            )));
            observing.logs = Some(dir);
        }
        Err(why) => observing.no_file = Some(why),
    }
    let format = devagotchi_diagnostics::console::format(
        config.log.format.as_deref(),
        devagotchi_diagnostics::console::stderr_is_terminal(),
    )?;
    layers.push(Box::new(devagotchi_diagnostics::console::layer(
        "hub",
        std::io::stderr(),
        format,
        level(config),
    )));
    layers.push(Box::new(devagotchi_store::metrics::layer()));
    if let Some(export) = export {
        let (otel, providers) = exporting(config, export)?;
        layers.extend(otel);
        (observing.tracer, observing.meter, observing.logger) =
            (Some(providers.0), Some(providers.1), Some(providers.2));
    }
    tracing_subscriber::registry()
        .with(layers)
        .try_init()
        .map_err(|error| error.to_string())?;
    if let Some(meter) = observing.meter() {
        install(&meter);
    }
    Ok(observing)
}

/// [`start`] as `serve` runs it: the export the config sets, else the telemetry provider in use;
/// a log that cannot start said on standard error, the hub going on without it; the install's
/// origin every emitted record carries; then what the operator reads of it at start-up.
pub async fn begin(
    config: &HubConfig,
    state_dir: &Path,
    store: &devagotchi_store::Store,
) -> Observing {
    let export = match Export::from_config(&config.otel) {
        Some(export) => Ok(Some(export)),
        None => from_provider(store, state_dir, config.otel.sample).await,
    };
    let observing = match start(
        config,
        state_dir,
        export.as_ref().ok().and_then(Option::as_ref),
    ) {
        Ok(observing) => observing,
        Err(why) => {
            // The log itself could not start: standard error is all there is to say it on.
            eprintln!("devagotchi hub: no log: {why}");
            Observing::default()
        }
    };
    // Where every record the hub emits comes from: its install id, read once (`ops::telemetry`).
    if let Err(error) =
        crate::ops::telemetry::service::know_origin(config, store, crate::machines::now_secs())
            .await
    {
        tracing::warn!(target: "hub", code = %error.code, "the install's id was not read: {}", error.message);
    }
    if let Some(why) = &observing.no_file {
        tracing::warn!(target: "hub", announce = true, "devagotchi hub: no JSON-lines log: {why}");
    }
    match (&export, observing.exporting()) {
        (Ok(Some(export)), true) => tracing::info!(
            target: "hub",
            announce = true,
            "devagotchi hub: sending traces, metrics and logs over OTLP to {} (set by {}), {}% of traces kept",
            export.endpoint,
            export.from,
            (export.sample * 100.0).round()
        ),
        (Err(why), _) => tracing::warn!(
            target: "hub",
            announce = true,
            "devagotchi hub: no OTLP export: the telemetry provider could not be read: {why}"
        ),
        _ => {}
    }
    observing
}

/// The export the telemetry provider in use (Cloud Admin › Settings › Providers) names, if one
/// is in use.
pub async fn from_provider(
    store: &devagotchi_store::Store,
    state_dir: &Path,
    sample: f64,
) -> Result<Option<Export>, String> {
    let sealer = crate::identity::Sealer::open(state_dir)?;
    let providers = crate::providers::service::Providers::new(store.clone(), sealer)?;
    let in_use = providers
        .in_use(devagotchi_providers::Kind::Telemetry)
        .await
        .map_err(|error| error.message)?;
    in_use
        .map(|in_use| Export::from_provider(in_use.provider, &in_use.credentials, sample))
        .transpose()
}

type Providers = (SdkTracerProvider, SdkMeterProvider, SdkLoggerProvider);

/// The OpenTelemetry layers and providers for `export`, its providers made the process's own.
pub fn exporting(config: &HubConfig, export: &Export) -> Result<(Vec<Boxed>, Providers), String> {
    let providers = providers(export)?;
    opentelemetry::global::set_text_map_propagator(
        opentelemetry_sdk::propagation::TraceContextPropagator::new(),
    );
    opentelemetry::global::set_tracer_provider(providers.0.clone());
    opentelemetry::global::set_meter_provider(providers.1.clone());
    Ok((layers(config, &providers), providers))
}

/// The tracing layers that hand spans and log events to `providers`: spans at info and above, and
/// log events at the log's level, never the exporter's own (which would export itself).
pub fn layers(config: &HubConfig, providers: &Providers) -> Vec<Boxed> {
    let quiet = Targets::new()
        .with_default(tracing::Level::TRACE)
        .with_target(
            "opentelemetry",
            tracing_subscriber::filter::LevelFilter::OFF,
        )
        .with_target(
            "opentelemetry_sdk",
            tracing_subscriber::filter::LevelFilter::OFF,
        )
        .with_target(
            "opentelemetry_otlp",
            tracing_subscriber::filter::LevelFilter::OFF,
        )
        .with_target("reqwest", tracing_subscriber::filter::LevelFilter::OFF)
        .with_target("hyper_util", tracing_subscriber::filter::LevelFilter::OFF)
        .with_target(
            devagotchi_store::metrics::SQLX_TARGET,
            tracing_subscriber::filter::LevelFilter::OFF,
        );
    let spans = tracing_opentelemetry::layer()
        .with_tracer(providers.0.tracer(SCOPE))
        .with_filter(
            Targets::new()
                .with_default(tracing::Level::INFO)
                .with_target(
                    devagotchi_store::metrics::SQLX_TARGET,
                    tracing_subscriber::filter::LevelFilter::OFF,
                ),
        );
    let logs = opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge::new(&providers.2)
        .with_filter(level(config))
        .with_filter(quiet);
    vec![Box::new(spans), Box::new(logs)]
}

/// The tracer, meter and logger providers that send to `export`.
pub fn providers(export: &Export) -> Result<Providers, String> {
    let headers: HashMap<String, String> = export.headers.iter().cloned().collect();
    let http = || Otlp::new().map_err(|why| format!("the OTLP client: {why}"));
    let failed = |what: &str, error: opentelemetry_otlp::ExporterBuildError| {
        format!("the OTLP {what} exporter for {}: {error}", export.endpoint)
    };
    let resource = Resource::builder()
        .with_service_name(SCOPE)
        .with_attributes([
            KeyValue::new("service.version", crate::ops::diagnostics::BUILD),
            KeyValue::new(
                "deployment.environment.name",
                crate::ops::diagnostics::channel(),
            ),
            KeyValue::new("os.type", std::env::consts::OS),
            KeyValue::new("host.arch", std::env::consts::ARCH),
        ])
        .build();
    let spans = opentelemetry_otlp::SpanExporter::builder()
        .with_http()
        .with_http_client(http()?)
        .with_endpoint(export.url("traces"))
        .with_headers(headers.clone())
        .with_timeout(EXPORT_TIMEOUT)
        .build()
        .map_err(|error| failed("trace", error))?;
    let metrics = opentelemetry_otlp::MetricExporter::builder()
        .with_http()
        .with_http_client(http()?)
        .with_endpoint(export.url("metrics"))
        .with_headers(headers.clone())
        .with_timeout(EXPORT_TIMEOUT)
        .build()
        .map_err(|error| failed("metric", error))?;
    let logs = opentelemetry_otlp::LogExporter::builder()
        .with_http()
        .with_http_client(http()?)
        .with_endpoint(export.url("logs"))
        .with_headers(headers)
        .with_timeout(EXPORT_TIMEOUT)
        .build()
        .map_err(|error| failed("log", error))?;
    let tracer = SdkTracerProvider::builder()
        .with_batch_exporter(spans)
        .with_sampler(Sampler::ParentBased(Box::new(Sampler::TraceIdRatioBased(
            export.sample,
        ))))
        .with_resource(resource.clone())
        .build();
    let meter = SdkMeterProvider::builder()
        .with_reader(
            PeriodicReader::builder(metrics)
                .with_interval(METRICS_EVERY)
                .build(),
        )
        .with_resource(resource.clone())
        .build();
    let logger = SdkLoggerProvider::builder()
        .with_batch_exporter(logs)
        .with_resource(resource)
        .build();
    Ok((tracer, meter, logger))
}

/// The OTLP exporters' HTTP client: the hub's own `reqwest`, run on a runtime of its own, so an
/// export from the SDK's background threads never needs the hub's runtime, nor holds it up.
#[derive(Debug, Clone)]
pub struct Otlp {
    http: reqwest::Client,
}

fn exporter_runtime() -> Result<&'static tokio::runtime::Runtime, String> {
    static RUNTIME: OnceLock<Result<tokio::runtime::Runtime, String>> = OnceLock::new();
    RUNTIME
        .get_or_init(|| {
            tokio::runtime::Builder::new_multi_thread()
                .worker_threads(1)
                .thread_name("otlp")
                .enable_all()
                .build()
                .map_err(|error| error.to_string())
        })
        .as_ref()
        .map_err(Clone::clone)
}

impl Otlp {
    pub fn new() -> Result<Self, String> {
        exporter_runtime()?;
        let http = reqwest::Client::builder()
            .timeout(EXPORT_TIMEOUT)
            .redirect(reqwest::redirect::Policy::none())
            .user_agent(SCOPE)
            .build()
            .map_err(|error| error.to_string())?;
        Ok(Self { http })
    }
}

#[async_trait::async_trait]
impl opentelemetry_http::HttpClient for Otlp {
    async fn send_bytes(
        &self,
        request: opentelemetry_http::Request<opentelemetry_http::Bytes>,
    ) -> Result<
        opentelemetry_http::Response<opentelemetry_http::Bytes>,
        opentelemetry_http::HttpError,
    > {
        let http = self.http.clone();
        let sent = exporter_runtime()?.spawn(async move {
            let (parts, body) = request.into_parts();
            let answer = http
                .request(parts.method, parts.uri.to_string())
                .headers(parts.headers)
                .body(body)
                .send()
                .await?;
            let mut response = opentelemetry_http::Response::builder().status(answer.status());
            for (name, value) in answer.headers() {
                response = response.header(name, value);
            }
            let body = answer.bytes().await?;
            Ok::<_, opentelemetry_http::HttpError>(response.body(body)?)
        });
        sent.await?
    }
}

/// The hub's own instruments, made once an export is set up.
struct Instruments {
    http_server: Histogram<f64>,
    http_client: Histogram<f64>,
    mcp_tool: Histogram<f64>,
    errors: Counter<u64>,
}

static INSTRUMENTS: OnceLock<Instruments> = OnceLock::new();

/// Make every owner's instruments from `meter`: the hub's and the store's.
pub fn install(meter: &Meter) {
    devagotchi_store::metrics::install(meter);
    let seconds = |name: &'static str, what: &'static str| {
        meter
            .f64_histogram(name)
            .with_unit("s")
            .with_description(what)
            .with_boundaries(model::SECONDS.to_vec())
            .build()
    };
    INSTRUMENTS.get_or_init(|| Instruments {
        http_server: seconds(model::HTTP_SERVER, "Each HTTP request the hub answered"),
        http_client: seconds(model::HTTP_CLIENT, "Each call to a provider's API"),
        mcp_tool: seconds(model::MCP_TOOL, "Each MCP tool call"),
        errors: meter
            .u64_counter(model::ERRORS)
            .with_description("Refusals and failures, by their code")
            .build(),
    });
}

/// One HTTP request answered: by its route template (none for a path no route matched).
pub fn http_server(seconds: f64, route: Option<&str>, method: &str, status: u16) {
    let Some(instruments) = INSTRUMENTS.get() else {
        return;
    };
    let mut attributes = vec![
        KeyValue::new("http.request.method", known_method(method)),
        KeyValue::new("http.response.status_code", i64::from(status)),
    ];
    if let Some(route) = route {
        attributes.push(KeyValue::new("http.route", route.to_string()));
    }
    if status >= 500 {
        attributes.push(KeyValue::new("error.type", status.to_string()));
    }
    instruments.http_server.record(seconds, &attributes);
}

/// The method as a label: one of HTTP's own, else `_OTHER` (the convention's word).
fn known_method(method: &str) -> &'static str {
    const KNOWN: [&str; 9] = [
        "GET", "HEAD", "POST", "PUT", "DELETE", "CONNECT", "OPTIONS", "TRACE", "PATCH",
    ];
    KNOWN
        .into_iter()
        .find(|known| *known == method)
        .unwrap_or("_OTHER")
}

/// One MCP tool call: `outcome` is `ok` or its refusal's code; `surface` is `hub`.
pub fn mcp_tool(seconds: f64, tool: &str, outcome: &str, known: bool) {
    if let Some(instruments) = INSTRUMENTS.get() {
        instruments.mcp_tool.record(
            seconds,
            &[
                KeyValue::new(
                    "tool",
                    if known {
                        model::code(tool).to_string()
                    } else {
                        model::OTHER.into()
                    },
                ),
                KeyValue::new("outcome", model::code(outcome).to_string()),
                KeyValue::new("surface", "hub"),
            ],
        );
    }
}

/// One call to a vendor's API at `host` (the catalog entry's, so a bounded set): its status, or
/// the transport's failure.
pub fn http_client(seconds: f64, host: &str, status: Option<u16>) {
    if let Some(instruments) = INSTRUMENTS.get() {
        let mut attributes = vec![KeyValue::new("server.address", host.to_string())];
        match status {
            Some(status) => attributes.push(KeyValue::new(
                "http.response.status_code",
                i64::from(status),
            )),
            None => attributes.push(KeyValue::new("error.type", "transport")),
        }
        instruments.http_client.record(seconds, &attributes);
    }
}

/// An audited action that was refused or failed: counted by its code and domain.
pub fn refused(tool: &str, outcome: &str) {
    if !model::is_error(outcome) {
        return;
    }
    if let Some(instruments) = INSTRUMENTS.get() {
        instruments.errors.add(
            1,
            &[
                KeyValue::new("code", model::code(outcome).to_string()),
                KeyValue::new("domain", model::domain(tool).to_string()),
            ],
        );
    }
}

/// A subscriber of `layers` alone, as [`start`] makes the process's: for the tests' own.
#[cfg(test)]
pub fn registry_with(layers: Vec<Boxed>) -> impl tracing::Subscriber + Send + Sync {
    tracing_subscriber::registry().with(layers)
}
