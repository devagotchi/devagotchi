//! `log` and `otel` in the hub's config: how much the hub logs and in what form, and where its
//! traces, metrics and logs go over OpenTelemetry's OTLP (`src/ops/observe/`,
//! `.ai/ops/patterns/measurement.md`, platform-foundations D6 and T1).
//!
//! ```jsonc
//! "log": {
//!   "level": "info",    // `RUST_LOG` syntax (`info,hub=debug`); DEVAGOTCHI_LOG over it
//!   "format": "auto"    // text on a terminal, JSON lines otherwise; DEVAGOTCHI_LOG_FORMAT over it
//! },
//! "otel": {
//!   "endpoint": "https://otel.example.com:4318", // OTEL_EXPORTER_OTLP_ENDPOINT over it
//!   "sample": 0.1       // the share of traces kept, 0 to 1; OTEL_TRACES_SAMPLER_ARG over it
//! }
//! ```
//!
//! Nothing is exported unless an endpoint is set here, in the environment, or by the telemetry
//! provider connected in Cloud Admin › Settings › Providers. The keys a collector wants never go
//! in this file: `OTEL_EXPORTER_OTLP_HEADERS` (`name=value,name=value`, from the secret store), or
//! the connected provider's sealed credentials.

use serde::Deserialize;

/// The variable that sets `otel.endpoint`, OpenTelemetry's own.
pub const OTLP_ENDPOINT_ENV: &str = "OTEL_EXPORTER_OTLP_ENDPOINT";
/// The variable that carries the collector's headers (its keys), OpenTelemetry's own.
pub const OTLP_HEADERS_ENV: &str = "OTEL_EXPORTER_OTLP_HEADERS";
/// The variable that sets `otel.sample`, OpenTelemetry's own.
pub const SAMPLE_ENV: &str = "OTEL_TRACES_SAMPLER_ARG";
/// The share of traces kept when nothing says (measurement.md rule 7).
pub const DEFAULT_SAMPLE: f64 = 0.1;

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct LogConfig {
    /// The level, `RUST_LOG` syntax; absent: `info`.
    pub level: Option<String>,
    /// `text`, `json` or `auto` (absent): what standard error gets.
    pub format: Option<String>,
}

impl LogConfig {
    pub(crate) fn from_env(mut self, env: &dyn Fn(&str) -> Option<String>) -> Result<Self, String> {
        let set = |name: &str| env(name).filter(|value| !value.trim().is_empty());
        if let Some(level) = set(devagotchi_diagnostics::logs::LOG_ENV) {
            self.level = Some(level.trim().to_string());
        }
        if let Some(format) = set(devagotchi_diagnostics::console::FORMAT_ENV) {
            self.format = Some(format.trim().to_string());
        }
        devagotchi_diagnostics::console::format(self.format.as_deref(), true)?;
        Ok(self)
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct OtelConfig {
    /// The collector's OTLP/HTTP address; the paths `/v1/traces`, `/v1/metrics` and `/v1/logs`
    /// go after it. `https://`, or `http://` (a collector beside the hub on its own network).
    pub endpoint: Option<String>,
    /// The share of traces kept, 0 to 1.
    pub sample: f64,
    /// `OTEL_EXPORTER_OTLP_HEADERS`, never from the file.
    #[serde(skip)]
    pub headers: Vec<(String, String)>,
}

impl Default for OtelConfig {
    fn default() -> Self {
        Self {
            endpoint: None,
            sample: DEFAULT_SAMPLE,
            headers: Vec::new(),
        }
    }
}

/// Whether OTLP may go to `endpoint`: an absolute `http://` or `https://` address with a host.
pub fn endpoint_allowed(endpoint: &str) -> bool {
    endpoint.len() <= 512
        && endpoint.parse::<http::Uri>().is_ok_and(|uri| {
            matches!(uri.scheme_str(), Some("https" | "http")) && uri.host().is_some()
        })
}

/// `name=value,name=value` as OpenTelemetry writes headers; a pair without `=` is refused.
pub fn headers(text: &str) -> Result<Vec<(String, String)>, String> {
    text.split(',')
        .map(str::trim)
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (name, value) = pair
                .split_once('=')
                .ok_or_else(|| format!("{OTLP_HEADERS_ENV}: each header is name=value"))?;
            let value = percent_encoding::percent_decode_str(value.trim())
                .decode_utf8_lossy()
                .to_string();
            Ok((name.trim().to_ascii_lowercase(), value))
        })
        .collect()
}

impl OtelConfig {
    pub(crate) fn from_env(mut self, env: &dyn Fn(&str) -> Option<String>) -> Result<Self, String> {
        let set = |name: &str| env(name).filter(|value| !value.trim().is_empty());
        if let Some(endpoint) = set(OTLP_ENDPOINT_ENV) {
            self.endpoint = Some(endpoint.trim().to_string());
        }
        if let Some(sample) = set(SAMPLE_ENV) {
            self.sample = sample
                .trim()
                .parse()
                .map_err(|_| format!("{SAMPLE_ENV}={sample:?}: a share from 0 to 1"))?;
        }
        if let Some(text) = set(OTLP_HEADERS_ENV) {
            self.headers = headers(&text)?;
        }
        self.check()?;
        Ok(self)
    }

    pub(crate) fn check(&self) -> Result<(), String> {
        if !(0.0..=1.0).contains(&self.sample) {
            return Err("otel.sample is a share from 0 to 1".into());
        }
        match &self.endpoint {
            Some(endpoint) if !endpoint_allowed(endpoint.trim()) => {
                Err("otel.endpoint is an http:// or https:// address with a host".into())
            }
            _ => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        }
    }

    #[test]
    fn nothing_is_exported_unless_an_endpoint_is_set_and_the_environment_wins() {
        let otel = OtelConfig::default().from_env(&env(&[])).unwrap();
        assert_eq!(otel.endpoint, None);
        assert_eq!(otel.sample, DEFAULT_SAMPLE);
        let otel = OtelConfig {
            endpoint: Some("https://file.example:4318".into()),
            ..OtelConfig::default()
        }
        .from_env(&env(&[
            (OTLP_ENDPOINT_ENV, "http://collector:4318"),
            (SAMPLE_ENV, "1"),
            (OTLP_HEADERS_ENV, "X-Honeycomb-Team=abc%3D, dd-api-key = k"),
        ]))
        .unwrap();
        assert_eq!(otel.endpoint.as_deref(), Some("http://collector:4318"));
        assert_eq!(otel.sample, 1.0);
        assert_eq!(
            otel.headers,
            [
                ("x-honeycomb-team".to_string(), "abc=".to_string()),
                ("dd-api-key".to_string(), "k".to_string())
            ]
        );
        for bad in [
            &[(SAMPLE_ENV, "2")][..],
            &[(OTLP_ENDPOINT_ENV, "collector:4318")][..],
            &[(OTLP_HEADERS_ENV, "no-equals")][..],
        ] {
            let pairs: &'static [(&'static str, &'static str)] = bad;
            assert!(
                OtelConfig::default().from_env(&env(pairs)).is_err(),
                "{bad:?}"
            );
        }
    }

    #[test]
    fn the_log_s_level_and_format_come_from_the_file_with_the_environment_over_it() {
        let log = LogConfig {
            level: Some("warn".into()),
            format: Some("text".into()),
        }
        .from_env(&env(&[("DEVAGOTCHI_LOG", "info,hub=debug")]))
        .unwrap();
        assert_eq!(log.level.as_deref(), Some("info,hub=debug"));
        assert_eq!(log.format.as_deref(), Some("text"));
        let refused = LogConfig::default().from_env(&env(&[("DEVAGOTCHI_LOG_FORMAT", "xml")]));
        assert!(refused.unwrap_err().contains("text, json or auto"));
    }
}
