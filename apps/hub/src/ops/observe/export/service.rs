//! The OTLP export (level 1): its providers, the tracing layers that feed them, the target it
//! sends to, and the switch that pauses it ([`on`], [`set_on`]) without a restart.

use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use opentelemetry::KeyValue;
use opentelemetry::trace::TracerProvider;
use opentelemetry_otlp::{WithExportConfig, WithHttpConfig};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::error::OTelSdkResult;
use opentelemetry_sdk::logs::SdkLoggerProvider;
use opentelemetry_sdk::metrics::data::ResourceMetrics;
use opentelemetry_sdk::metrics::exporter::PushMetricExporter;
use opentelemetry_sdk::metrics::{PeriodicReader, SdkMeterProvider, Temporality};
use opentelemetry_sdk::trace::{Sampler, SdkTracerProvider};
use tracing_subscriber::filter::{FilterExt, Targets, dynamic_filter_fn};
use tracing_subscriber::layer::Layer;

use crate::engine::config::HubConfig;
use crate::ops::observe::model::Export;
use crate::ops::observe::service::{Boxed, METRICS_EVERY, SCOPE};

/// How long one export may take.
pub const EXPORT_TIMEOUT: Duration = Duration::from_secs(10);

/// Whether the export sends now (level 1's flag, `observe.service`): off until the levels read it.
static ON: AtomicBool = AtomicBool::new(false);

/// Where this process sends, once it was set up to.
static TARGET: OnceLock<Target> = OnceLock::new();

/// Whether the export sends now.
pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// Send (`true`) or pause (`false`) from now on.
pub fn set_on(on: bool) {
    ON.store(on, Ordering::Relaxed);
}

/// What this process exports to, as the levels show it: the collector's host (never its path,
/// keys or headers), who named it, and the share of traces kept.
#[derive(Debug, Clone, PartialEq)]
pub struct Target {
    pub host: String,
    pub from: String,
    pub sample: f64,
}

/// The target this process sends to, if it was set up with one at start.
pub fn target() -> Option<&'static Target> {
    TARGET.get()
}

/// Remember `export` as this process's target.
pub fn know(export: &Export) {
    let host = export
        .endpoint
        .split("://")
        .nth(1)
        .unwrap_or(&export.endpoint)
        .split(['/', '?', '#'])
        .next()
        .unwrap_or_default()
        .rsplit('@')
        .next()
        .unwrap_or_default()
        .to_string();
    let _ = TARGET.set(Target {
        host,
        from: export.from.clone(),
        sample: export.sample,
    });
}

/// The export the telemetry provider in use (Cloud Admin › Settings › Providers) names, if one
/// is in use.
pub async fn from_provider(
    store: &devagotchi_store::Store,
    state_dir: &Path,
    sample: f64,
) -> Result<Option<Export>, String> {
    let sealer = crate::identity::Sealer::open(state_dir)?;
    let providers = crate::ops::providers::service::Providers::new(store.clone(), sealer)?;
    let in_use = providers
        .in_use(devagotchi_providers::Kind::Telemetry)
        .await
        .map_err(|error| error.message)?;
    in_use
        .map(|in_use| Export::from_provider(in_use.provider, &in_use.credentials, sample))
        .transpose()
}

pub type Providers = (SdkTracerProvider, SdkMeterProvider, SdkLoggerProvider);

/// The OpenTelemetry layers and providers for `export`, its tracer made the process's own; the
/// meter is `meter` (the hub's in-process reader's, `observe::measure`) with the export's reader
/// beside it.
pub fn exporting(
    config: &HubConfig,
    export: &Export,
    meter: opentelemetry_sdk::metrics::MeterProviderBuilder,
) -> Result<(Vec<Boxed>, Providers), String> {
    let providers = providers(export, meter)?;
    opentelemetry::global::set_text_map_propagator(
        opentelemetry_sdk::propagation::TraceContextPropagator::new(),
    );
    opentelemetry::global::set_tracer_provider(providers.0.clone());
    know(export);
    Ok((layers(config, &providers), providers))
}

/// The tracing layers that hand spans and log events to `providers` while the export is on:
/// spans at info and above, and log events at the log's level, never the exporter's own (which
/// would export itself).
pub fn layers(config: &HubConfig, providers: &Providers) -> Vec<Boxed> {
    use tracing_subscriber::filter::LevelFilter;
    let quiet = Targets::new()
        .with_default(tracing::Level::TRACE)
        .with_target("opentelemetry", LevelFilter::OFF)
        .with_target("opentelemetry_sdk", LevelFilter::OFF)
        .with_target("opentelemetry_otlp", LevelFilter::OFF)
        .with_target("reqwest", LevelFilter::OFF)
        .with_target("hyper_util", LevelFilter::OFF)
        .with_target(devagotchi_store::metrics::SQLX_TARGET, LevelFilter::OFF);
    let sending = || dynamic_filter_fn(|_, _| on());
    let spans = tracing_opentelemetry::layer()
        .with_tracer(providers.0.tracer(SCOPE))
        .with_filter(
            Targets::new()
                .with_default(tracing::Level::INFO)
                .with_target(devagotchi_store::metrics::SQLX_TARGET, LevelFilter::OFF)
                .and(sending()),
        );
    let logs = opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge::new(&providers.2)
        .with_filter(devagotchi_diagnostics::logs::level(
            config.log.level.as_deref(),
        ))
        .with_filter(quiet.and(sending()));
    vec![Box::new(spans), Box::new(logs)]
}

/// The tracer and logger providers that send to `export`, and `meter` with a reader that sends
/// to it too (paused while [`on`] is not).
pub fn providers(
    export: &Export,
    meter: opentelemetry_sdk::metrics::MeterProviderBuilder,
) -> Result<Providers, String> {
    let headers: HashMap<String, String> = export.headers.iter().cloned().collect();
    let http = || Otlp::new().map_err(|why| format!("the OTLP client: {why}"));
    let failed = |what: &str, error: opentelemetry_otlp::ExporterBuildError| {
        format!("the OTLP {what} exporter for {}: {error}", export.endpoint)
    };
    let resource = resource();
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
    let meter = meter
        .with_reader(
            PeriodicReader::builder(Gated(metrics))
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

/// What every record the hub exports says it comes from.
pub fn resource() -> Resource {
    Resource::builder()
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
        .build()
}

/// The OTLP metric exporter, sending only while the export is [`on`].
#[derive(Debug)]
pub struct Gated(opentelemetry_otlp::MetricExporter);

impl PushMetricExporter for Gated {
    async fn export(&self, metrics: &ResourceMetrics) -> OTelSdkResult {
        if !on() {
            return Ok(());
        }
        self.0.export(metrics).await
    }

    fn force_flush(&self) -> OTelSdkResult {
        self.0.force_flush()
    }

    fn shutdown_with_timeout(&self, timeout: Duration) -> OTelSdkResult {
        self.0.shutdown_with_timeout(timeout)
    }

    fn temporality(&self) -> Temporality {
        self.0.temporality()
    }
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
