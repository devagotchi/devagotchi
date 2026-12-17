//! The product's hosts (commercial-launch 1.1): the public site, sign-in, the MCP endpoint and
//! the public API, each on a host of its own beside the app, which stays at `public_url`.
//!
//! ```json
//! "hosts": {
//!   "site": "devagotchi.com",       // the public site: landing, docs, legal
//!   "auth": "auth.devagotchi.com",  // sign-in for everyone, and the OAuth issuer
//!   "mcp": "mcp.devagotchi.com",    // where AI apps connect
//!   "api": "api.devagotchi.com"     // the public API for integrations
//! }
//! ```
//!
//! Every host is the site's domain or a name under it, the app's (`public_url`) too, so one
//! passkey relying party (the site's domain) and one session cookie cover them all. Absent:
//! everything answers at `public_url`, as a self-hosted hub does. Which path answers on which
//! host is `web/hosts/mod.rs`.

use serde::Deserialize;

use super::{AuthConfig, HubConfig, urls::url_host};
use crate::tenancy::hosts::model::normalize;

/// The hosts as JSON over the file's `hosts` (`null` clears them): how a deploy sets them.
pub const HOSTS_ENV: &str = "DEVAGOTCHI_HUB_HOSTS";

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct HostsConfig {
    /// The public site, and the parent domain of every other host.
    pub site: String,
    /// Sign-in and the OAuth authorization server.
    pub auth: String,
    /// The MCP endpoint and its protected-resource metadata.
    pub mcp: String,
    /// The public API (the app answers `/api` too, for its own pages).
    pub api: String,
}

impl HostsConfig {
    /// Each host a lowercase name with a dot, none twice, the app's (`public_url`'s) among
    /// them, and every one the site's domain or under it.
    pub(super) fn check(&self, public_url: &str) -> Result<(), String> {
        let app = url_host(public_url)
            .ok_or_else(|| format!("hosts: public_url {public_url:?} names no host"))?;
        let named = [
            ("site", self.site.as_str()),
            ("auth", self.auth.as_str()),
            ("mcp", self.mcp.as_str()),
            ("api", self.api.as_str()),
        ];
        for (role, host) in named {
            let plain = normalize(host).is_some_and(|normal| normal == host)
                && host.contains('.')
                && !host.contains(':')
                && host.parse::<std::net::IpAddr>().is_err();
            if !plain {
                return Err(format!(
                    "hosts.{role} {host:?} must be a lowercase host name like {role}.example.com, without scheme or port"
                ));
            }
        }
        let mut all: Vec<&str> = named.iter().map(|(_, host)| *host).collect();
        all.push(app.as_str());
        for (index, host) in all.iter().enumerate() {
            if all[..index].contains(host) {
                return Err(format!(
                    "hosts: {host} is named twice (the app is public_url's host, {app})"
                ));
            }
            if *host != self.site && !host.ends_with(&format!(".{}", self.site)) {
                return Err(format!(
                    "hosts: {host} is not under the site's domain {}; every host, public_url's too, is the site or a name under it",
                    self.site
                ));
            }
        }
        Ok(())
    }
}

/// `host`'s address in the scheme and port of `public_url`: `https://auth.example.com`, or
/// `http://auth.example.localhost:5173` in development.
pub(crate) fn url_of(host: &str, public_url: &str) -> String {
    let (scheme, rest) = public_url
        .split_once("://")
        .unwrap_or(("https", public_url));
    let authority = rest.split('/').next().unwrap_or_default();
    let port = authority
        .rsplit_once(':')
        .filter(|(_, port)| !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()))
        .map(|(_, port)| format!(":{port}"))
        .unwrap_or_default();
    format!("{scheme}://{host}{port}")
}

/// `DEVAGOTCHI_HUB_HOSTS` (JSON) over the file's `hosts`: how a deploy sets them from `.env`;
/// `null` clears them, and an empty value keeps the file's.
pub(super) fn from_env(
    file: Option<HostsConfig>,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Option<HostsConfig>, String> {
    match env(HOSTS_ENV).filter(|hosts| !hosts.trim().is_empty()) {
        Some(hosts) => {
            serde_json::from_str(hosts.trim()).map_err(|error| format!("{HOSTS_ENV}: {error}"))
        }
        None => Ok(file),
    }
}

/// The hosts check out against the app's address, and sign-in is the hub's own: it moves to
/// `hosts.auth`.
pub(super) fn validate(config: &HubConfig) -> Result<(), String> {
    let Some(hosts) = &config.hosts else {
        return Ok(());
    };
    hosts.check(&config.public_url)?;
    if !config.has_accounts() {
        return Err(
            "hosts need the hub's own accounts (auth.mode hub): sign-in moves to hosts.auth".into(),
        );
    }
    Ok(())
}

/// Where each part of the product is reached: on its own host when `hosts` names one, else at
/// `public_url`, the app's address. No trailing slash.
impl HubConfig {
    fn at(&self, host: impl Fn(&HostsConfig) -> &str) -> String {
        match &self.hosts {
            Some(hosts) => url_of(host(hosts), &self.public_url),
            None => self.public_url.trim_end_matches('/').to_string(),
        }
    }

    /// The public site.
    pub fn site_url(&self) -> String {
        self.at(|hosts| &hosts.site)
    }

    /// Sign-in and the OAuth authorization server.
    pub fn auth_url(&self) -> String {
        self.at(|hosts| &hosts.auth)
    }

    /// Where a sign-in provider (Google, GitHub, an OpenID Connect one) sends a person back: on
    /// sign-in's host, the address its operator registers with the provider.
    pub fn provider_callback(&self, provider: &str) -> String {
        format!("{}/auth/provider/{provider}/callback", self.auth_url())
    }

    /// The MCP endpoint's host (the endpoint is its `/mcp`).
    pub fn mcp_url(&self) -> String {
        self.at(|hosts| &hosts.mcp)
    }

    /// The MCP endpoint AI apps are given: `mcp_url`'s `/mcp`.
    pub fn mcp_endpoint(&self) -> String {
        format!("{}/mcp", self.mcp_url())
    }

    /// The public API.
    pub fn api_url(&self) -> String {
        self.at(|hosts| &hosts.api)
    }

    /// The passkeys' relying party, in hub mode: `auth.rp_id`, else the site's domain when
    /// the product has hosts of its own (`hosts`), so a passkey made on one works on all of
    /// them, else the hub's own host.
    pub fn rp_id(&self) -> Option<String> {
        match &self.auth {
            AuthConfig::Hub {
                rp_id: Some(rp_id), ..
            } => Some(rp_id.clone()),
            AuthConfig::Hub { rp_id: None, .. } => match &self.hosts {
                Some(hosts) => Some(hosts.site.clone()),
                None => url_host(&self.public_url),
            },
            _ => None,
        }
    }

    /// The operations panel's address (commercial-launch 1.7): the app's own while it is an IP
    /// address, a server no domain points at yet, where the founder claims it. `None` on a
    /// domain. The built-in account signs in only here; a browser makes no passkey for an IP.
    pub fn panel_url(&self) -> Option<&str> {
        url_host(&self.public_url)
            .is_some_and(|host| host.parse::<std::net::IpAddr>().is_ok())
            .then_some(self.public_url.as_str())
    }

    /// Whether a request whose `Host` header was `host` came to the operations panel.
    pub fn on_panel(&self, host: &str) -> bool {
        self.panel_url()
            .and_then(crate::identity::web::passkeys::origin_of)
            .and_then(|origin| {
                origin
                    .split_once("://")
                    .map(|(_, authority)| authority.to_string())
            })
            .is_some_and(|authority| authority.eq_ignore_ascii_case(host.trim()))
    }
}
