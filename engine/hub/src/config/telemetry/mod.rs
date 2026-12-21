//! `telemetry` in the hub's config: whether this hub sends its daily telemetry report to the
//! project, where to, and whether this hub receives other hubs' reports (`src/ops/telemetry/`,
//! `.ai/archive/hub-feedback/telemetry-and-feedback.md`).
//!
//! ```jsonc
//! "telemetry": {
//!   "enabled": true,     // the default; false: nothing is made or sent
//!   "endpoint": "https://…/api/v1/telemetry/reports", // the site's links.telemetry unless set
//!   "receive": false     // true only on the project's own hub: take other hubs' reports
//! }
//! ```
//!
//! Set at deploy, never on a page: telemetry is part of the free edition, and turning it off is
//! a deploy's choice (`DEVAGOTCHI_TELEMETRY=off`), written down in `docs/telemetry.md`.
//! `DEVAGOTCHI_TELEMETRY_ENDPOINT` and `DEVAGOTCHI_TELEMETRY_RECEIVE` set the other two. A
//! development build and a run under CI (`CI` set) send nothing (`crate::ops::telemetry::status`).

use serde::Deserialize;

use super::urls::loopback_http;

/// The environment variable that sets `telemetry.enabled`: `on` or `off`.
pub const ENABLED_ENV: &str = "DEVAGOTCHI_TELEMETRY";
/// The environment variable that sets `telemetry.endpoint`.
pub const ENDPOINT_ENV: &str = "DEVAGOTCHI_TELEMETRY_ENDPOINT";
/// The environment variable that sets `telemetry.receive`: `on` or `off`.
pub const RECEIVE_ENV: &str = "DEVAGOTCHI_TELEMETRY_RECEIVE";
/// The variable CI systems set; a hub running under one sends nothing.
pub const CI_ENV: &str = "CI";

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct TelemetryConfig {
    /// Whether this hub makes and sends its daily report. On unless its deploy turns it off.
    pub enabled: bool,
    /// Where the report goes: `https://`, or `http://` to this machine's loopback. Unset: the
    /// site's `links.telemetry`, the project's own hub (`crate::ops::telemetry::endpoint`).
    pub endpoint: Option<String>,
    /// Whether this hub takes other hubs' reports at `POST /api/v1/telemetry/reports`.
    pub receive: bool,
    /// Whether the hub runs under CI (`CI` set and not `false`): then it sends nothing.
    #[serde(skip)]
    pub ci: bool,
}

impl Default for TelemetryConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            endpoint: None,
            receive: false,
            ci: false,
        }
    }
}

fn switch(name: &str, value: &str) -> Result<bool, String> {
    match value.trim() {
        "on" => Ok(true),
        "off" => Ok(false),
        other => Err(format!("{name}={other:?}: on or off")),
    }
}

/// Whether a report may go to `endpoint`: `https://`, or `http://` to this machine's loopback.
pub fn endpoint_allowed(endpoint: &str) -> bool {
    let https = endpoint
        .parse::<http::Uri>()
        .is_ok_and(|uri| uri.scheme_str() == Some("https") && uri.host().is_some());
    endpoint.len() <= 512 && (https || loopback_http(endpoint))
}

impl TelemetryConfig {
    pub(crate) fn check(&self) -> Result<(), String> {
        match &self.endpoint {
            Some(endpoint) if !endpoint_allowed(endpoint.trim()) => Err(
                "telemetry.endpoint is an https:// URL, or http:// to this machine's loopback"
                    .into(),
            ),
            _ => Ok(()),
        }
    }

    /// The file's settings with the environment's over them.
    pub(crate) fn from_env(mut self, env: &dyn Fn(&str) -> Option<String>) -> Result<Self, String> {
        let set = |name: &str| env(name).filter(|value| !value.trim().is_empty());
        if let Some(value) = set(ENABLED_ENV) {
            self.enabled = switch(ENABLED_ENV, &value)?;
        }
        if let Some(value) = set(ENDPOINT_ENV) {
            self.endpoint = Some(value.trim().to_string());
        }
        if let Some(value) = set(RECEIVE_ENV) {
            self.receive = switch(RECEIVE_ENV, &value)?;
        }
        self.ci = set(CI_ENV).is_some_and(|value| !value.trim().eq_ignore_ascii_case("false"));
        Ok(self)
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
    fn telemetry_is_on_unless_the_deploy_turns_it_off_and_receiving_is_off() {
        let telemetry = TelemetryConfig::default();
        assert!(telemetry.enabled && !telemetry.receive && !telemetry.ci);
        assert_eq!(
            telemetry.endpoint, None,
            "the site's link unless the deploy sets one"
        );
        telemetry.check().unwrap();
        let empty: TelemetryConfig = serde_json::from_str("{}").unwrap();
        assert_eq!(empty, telemetry);
        assert!(serde_json::from_str::<TelemetryConfig>(r#"{"on": false}"#).is_err());
        assert!(serde_json::from_str::<TelemetryConfig>(r#"{"ci": true}"#).is_err());
    }

    #[test]
    fn the_environment_turns_it_off_points_it_at_a_receiver_and_says_ci() {
        let telemetry = TelemetryConfig::default()
            .from_env(&env(&[
                (ENABLED_ENV, "off"),
                (ENDPOINT_ENV, "http://127.0.0.1:9/api/v1/telemetry/reports"),
                (RECEIVE_ENV, "on"),
                (CI_ENV, "true"),
            ]))
            .unwrap();
        assert!(!telemetry.enabled && telemetry.receive && telemetry.ci);
        telemetry.check().unwrap();
        let not_ci = TelemetryConfig::default()
            .from_env(&env(&[(CI_ENV, "false")]))
            .unwrap();
        assert!(!not_ci.ci);
        let wrong = TelemetryConfig::default().from_env(&env(&[(ENABLED_ENV, "no")]));
        assert!(wrong.unwrap_err().contains(ENABLED_ENV));
    }

    #[test]
    fn a_report_goes_only_over_https_or_to_this_machine() {
        for bad in [
            "http://example.com/r",
            "ftp://example.com/r",
            "example.com/r",
            "",
            "https://",
        ] {
            let telemetry = TelemetryConfig {
                endpoint: Some(bad.into()),
                ..TelemetryConfig::default()
            };
            assert!(telemetry.check().is_err(), "{bad:?}");
        }
    }
}
