//! The hub's one logging and telemetry setup ([`start`], [`begin`], [`running`]), and the
//! instruments every owner records into ([`http_server`], [`mcp_tool`], [`http_client`],
//! [`refused`]). The instruments always exist: the hub's own reader of them (`observe::measure`)
//! keeps each minute in its Postgres, and an export (`observe::export`, level 1) sends the same to
//! a collector when one is set.

use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use opentelemetry::KeyValue;
use opentelemetry::metrics::{Counter, Histogram, Meter, MeterProvider};
use opentelemetry_sdk::logs::SdkLoggerProvider;
use opentelemetry_sdk::metrics::{PeriodicReader, SdkMeterProvider};
use opentelemetry_sdk::trace::SdkTracerProvider;
use tracing_subscriber::Registry;
use tracing_subscriber::filter::{EnvFilter, FilterExt, LevelFilter, Targets};
use tracing_subscriber::layer::{Layer, SubscriberExt};
use tracing_subscriber::util::SubscriberInitExt;

use super::export::service as export;
use super::measure::{model::Row, service::Rollups};
use super::model::{self, Export};
use crate::engine::config::HubConfig;

/// How often metrics are read: the hub's own reader and the export's (OpenTelemetry's default).
pub const METRICS_EVERY: Duration = Duration::from_secs(60);
/// The name the hub's spans, metrics and logs are under (white-label: no product name).
pub const SCOPE: &str = "hub";

/// A layer of the hub's subscriber.
pub type Boxed = Box<dyn Layer<Registry> + Send + Sync>;

/// What [`start`] set up: the providers to flush and stop when the hub stops, and the queue of
/// the hub's own reader of its metrics until [`running`] writes from it.
#[derive(Default)]
pub struct Observing {
    pub logs: Option<std::path::PathBuf>,
    tracer: Option<SdkTracerProvider>,
    meter: Option<SdkMeterProvider>,
    logger: Option<SdkLoggerProvider>,
    rollups: Option<tokio::sync::mpsc::Receiver<Vec<Row>>>,
    /// Why the JSON-lines file could not be opened, said once the log is up.
    pub no_file: Option<String>,
}

impl Observing {
    /// The meter.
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

/// The layer that collects each request's trace (`observe::traces`): spans and log lines at info
/// and up (and debug where a level asks), and every statement's timing.
fn recorder() -> Boxed {
    let wanted = Targets::new()
        .with_default(tracing::Level::INFO)
        .with_target(devagotchi_store::metrics::SQLX_TARGET, LevelFilter::TRACE)
        .with_target("opentelemetry", LevelFilter::OFF)
        .with_target("opentelemetry_sdk", LevelFilter::OFF)
        .with_target("opentelemetry_otlp", LevelFilter::OFF)
        .or(devagotchi_diagnostics::logs::debug_filter());
    Box::new(super::traces::service::Recorder.with_filter(wanted))
}

/// The hub's subscriber: its JSON-lines file under `state_dir`, its standard error, the store's
/// statement timings, each request's trace, the hub's own reader of its metrics, and with
/// `export` the OpenTelemetry layers and the export's reader, its providers set as the process's
/// own and the instruments made. Once per process.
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
    layers.push(recorder());
    super::traces::service::set_sample(config.otel.sample);
    let (rollups, received) = Rollups::new();
    observing.rollups = Some(received);
    let meter = SdkMeterProvider::builder()
        .with_reader(
            PeriodicReader::builder(rollups)
                .with_interval(METRICS_EVERY)
                .build(),
        )
        .with_resource(export::resource());
    let meter = match export {
        Some(export) => {
            let (otel, providers) = export::exporting(config, export, meter)?;
            layers.extend(otel);
            observing.tracer = Some(providers.0);
            observing.logger = Some(providers.2);
            providers.1
        }
        None => meter.build(),
    };
    opentelemetry::global::set_meter_provider(meter.clone());
    observing.meter = Some(meter);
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
        None => export::from_provider(store, state_dir, config.otel.sample).await,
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
    if let Err(error) = crate::ops::telemetry::service::know_origin(
        config,
        store,
        crate::engine::system::now_secs(),
    )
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
            "devagotchi hub: traces, metrics and logs go over OTLP to {} (set by {}) while diagnostic level 1 (observe.service) is on, {}% of traces kept",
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

/// What runs beside the hub once its parts exist: the levels it reads into memory, the levels
/// the meter reads each minute (`gauges`), and the tasks that keep its measurements, errors and
/// traces in `store` (`measure`, `errors`, `traces`).
pub async fn running(
    observing: &mut Observing,
    hub: &crate::clients::mcp::Hub,
    store: &devagotchi_store::Store,
) {
    let levels = &hub.audit.diagnostics.levels;
    if let Err(error) = levels.refresh(crate::engine::system::now_secs()).await {
        tracing::warn!(target: "hub", code = %error.code, "levels: {}", error.message);
    }
    tokio::spawn(super::levels::service::watch(hub.clone()));
    if let Some(meter) = observing.meter() {
        super::gauges::service::watch(&meter, hub, store);
    }
    if let Some(received) = observing.rollups.take() {
        tokio::spawn(super::measure::service::run(
            store.clone(),
            super::measure::service::process_id(),
            received,
        ));
    }
    tokio::spawn(super::errors::service::run(store.clone()));
    tokio::spawn(super::traces::service::run(store.clone()));
}

/// The hub's own instruments.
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

/// One MCP tool call: `outcome` is `ok` or its refusal's code; `surface` is `hub`; `machine` when
/// it went to a machine (its `via`).
pub fn mcp_tool(seconds: f64, tool: &str, outcome: &str, known: bool, machine: bool) {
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
                KeyValue::new("via", if machine { "machine" } else { "hub" }),
            ],
        );
    }
}

/// One call to a vendor's API at `host` (the catalog entry's, so a bounded set): its status, or
/// the transport's failure. In the request being served, a span of its trace too.
pub fn http_client(seconds: f64, host: &str, status: Option<u16>) {
    super::traces::service::outside(host, seconds, status);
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

/// The trace recorder layer alone, for the tests' own subscriber.
#[cfg(test)]
pub fn recorder_for_tests() -> Boxed {
    recorder()
}
