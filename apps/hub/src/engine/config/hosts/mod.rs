//! The install's own names for the product's parts (commercial-launch 1.1, ADR 0011): the public
//! site, sign-in, the MCP endpoint, the public API and the operations panel, each a name of its
//! own beside the app, which stays at `public_url`.
//!
//! ```json
//! "hosts": {
//!   "site": "example.com",       // the public site: landing, docs, legal
//!   "auth": "auth.example.com",  // sign-in, and the OAuth issuer
//!   "mcp": "mcp.example.com",    // where AI apps connect
//!   "api": "api.example.com",    // the public API for integrations
//!   "ops": "ops.example.com"     // Cloud Admin
//! }
//! ```
//!
//! These are where the service's list of names (`crate::deployment::hosts`) starts: written to it at every
//! start where missing, each name with its part. Any name, any ending; none needs to be under
//! another (passkeys work on the relying party's domain and the names under it alone, the
//! site's by default). Every part answers under its path on every name either way; absent,
//! everything answers at `public_url` and on the server's address, as a self-hosted hub does.

use serde::Deserialize;

use super::{AuthConfig, HubConfig, urls::url_host};
use crate::commercial::tenancy::hosts::model::normalize;
use crate::deployment::hosts::Part;

/// The hosts as JSON over the file's `hosts` (`null` clears them): how a deploy sets them.
pub const HOSTS_ENV: &str = "DEVAGOTCHI_HUB_HOSTS";

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct HostsConfig {
    /// The public site, and the passkeys' relying party unless `auth.rp_id` names another.
    pub site: String,
    /// Sign-in and the OAuth authorization server.
    pub auth: String,
    /// The MCP endpoint and its protected-resource metadata.
    pub mcp: String,
    /// The public API (every name answers `/api` too, for its own pages).
    pub api: String,
    /// The operations panel: Cloud Admin, the hub's settings and the operator page, apart from
    /// the customers' app (docs/platform.md, "The addresses"). Without it, at `/ops` on every name.
    #[serde(default)]
    pub ops: Option<String>,
}

impl HostsConfig {
    /// Each host a lowercase name with a dot, any ending, none twice, the app's (`public_url`'s)
    /// among them.
    pub(super) fn check(&self, public_url: &str) -> Result<(), String> {
        let app = url_host(public_url)
            .ok_or_else(|| format!("hosts: public_url {public_url:?} names no host"))?;
        let mut named = vec![
            ("site", self.site.as_str()),
            ("auth", self.auth.as_str()),
            ("mcp", self.mcp.as_str()),
            ("api", self.api.as_str()),
        ];
        if let Some(ops) = &self.ops {
            named.push(("ops", ops.as_str()));
        }
        for &(role, host) in &named {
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

/// Where each part of the product is reached (ADR 0011): inside a request, the part's own name
/// once it is proven, else the name the request came on (`crate::deployment::hosts::paths::service::url`);
/// outside one (the command line, the hub's log), the install's configured address for it. No
/// trailing slash.
impl HubConfig {
    /// The install's configured address for `part`: its host in `hosts` when that names one,
    /// else `public_url`, the app's address. What a URL written outside a request names.
    pub(crate) fn configured_url(&self, part: Part) -> String {
        let named = self.hosts.as_ref().and_then(|hosts| match part {
            Part::Site => Some(hosts.site.as_str()),
            Part::Auth => Some(hosts.auth.as_str()),
            Part::Mcp => Some(hosts.mcp.as_str()),
            Part::Api => Some(hosts.api.as_str()),
            Part::Ops => hosts.ops.as_deref(),
            Part::App => None,
        });
        match named {
            Some(host) => url_of(host, &self.public_url),
            None => self.public_url.trim_end_matches('/').to_string(),
        }
    }

    fn reached(&self, part: Part) -> String {
        crate::deployment::hosts::paths::service::url(self, part)
    }

    /// The public site.
    pub fn site_url(&self) -> String {
        self.reached(Part::Site)
    }

    /// The app.
    pub fn app_url(&self) -> String {
        self.reached(Part::App)
    }

    /// Sign-in and the OAuth authorization server.
    pub fn auth_url(&self) -> String {
        self.reached(Part::Auth)
    }

    /// Where a sign-in provider (Google, GitHub, an OpenID Connect one) sends a person back: the
    /// name the sign-in started on, whose session it opens (ADR 0011). Its operator registers this
    /// address with the provider for each name people sign in on.
    pub fn provider_callback(&self, provider: &str) -> String {
        let base = match crate::deployment::hosts::paths::service::here() {
            Some(here) if here.own => here.origin,
            _ => self.auth_url(),
        };
        format!("{base}/auth/provider/{provider}/callback")
    }

    /// The MCP endpoint's address (the endpoint is its `/mcp`).
    pub fn mcp_url(&self) -> String {
        self.reached(Part::Mcp)
    }

    /// The MCP endpoint AI apps are given: `mcp_url`'s `/mcp`.
    pub fn mcp_endpoint(&self) -> String {
        format!("{}/mcp", self.mcp_url())
    }

    /// The public API.
    pub fn api_url(&self) -> String {
        self.reached(Part::Api)
    }

    /// The passkeys' relying party, in hub mode: `auth.rp_id`, else the site's domain when
    /// the product has hosts of its own (`hosts`), so a passkey made on one works on all of
    /// them, else the hub's own host. A browser makes a passkey only on this domain or a name
    /// under it: on an IP address and on other names, sign-in is by password.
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
}
