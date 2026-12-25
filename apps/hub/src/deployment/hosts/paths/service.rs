//! The name a request came on ([`Here`]), and where each part is reached from it ([`url`]): the
//! part's own name once it is proven, else the name the request came on. Never a configured
//! default inside a request; outside one (the command line, the hub's log), the install's.

use std::net::IpAddr;
use std::sync::Arc;

use super::model::Part;
use crate::deployment::hosts::service::Snapshot;
use crate::engine::config::{HubConfig, hosts::url_of, url_host};

/// The name a request came on, as the hub answers it.
#[derive(Debug, Clone)]
pub struct Here {
    /// Lowercase, without port or brackets.
    pub name: String,
    /// `<scheme>://<name>[:<port>]`, as the browser writes this page's origin.
    pub origin: String,
    /// Whether it is one of the service's own names (on the list, an address, or loopback), not
    /// a tenant's.
    pub own: bool,
    pub snapshot: Arc<Snapshot>,
}

tokio::task_local! {
    static HERE: Here;
}

/// Serve `request` as having come on `here`.
pub async fn serve_at<F: std::future::Future>(here: Here, request: F) -> F::Output {
    HERE.scope(here, request).await
}

/// The name the request being served came on; `None` outside a request.
pub fn here() -> Option<Here> {
    HERE.try_with(Clone::clone).ok()
}

/// `<scheme>://<host>[:<port>]` for a request that named `host` (with its port, as it named
/// it), in the scheme of the hub's public URL.
pub fn origin_of(authority: &str, public_url: &str) -> String {
    let scheme = if public_url.starts_with("http://") {
        "http"
    } else {
        "https"
    };
    format!("{scheme}://{authority}")
}

impl Here {
    /// Where `part` is reached from here: its own name once proven, else this name when it is
    /// one of the service's own, else the install's address for it (a tenant's host).
    pub fn url_of(&self, config: &HubConfig, part: Part) -> String {
        if let Some(own) = self.snapshot.proven(part) {
            return url_of(own, &config.public_url);
        }
        if self.own {
            return self.origin.clone();
        }
        config.configured_url(part)
    }

    /// `part`'s address when it is on another name than this one: where to send a person.
    pub fn elsewhere(&self, config: &HubConfig, part: Part) -> Option<String> {
        let url = self.url_of(config, part);
        (url != self.origin).then_some(url)
    }
}

/// Where `part` is reached from the request being served ([`Here::url_of`]); outside a request,
/// the install's configured address for it (the command line, the hub's own log).
pub fn url(config: &HubConfig, part: Part) -> String {
    match here() {
        Some(here) => here.url_of(config, part),
        None => config.configured_url(part),
    }
}

/// The address the request being served came on, when it is one of the service's own names, even
/// once `part` has a proven name of its own; else the install's address for `part`. What the AI
/// address and its protected-resource metadata name: an MCP client refuses a resource at another
/// address than the one it was given.
pub fn url_here(config: &HubConfig, part: Part) -> String {
    match here() {
        Some(here) if here.own => here.origin,
        _ => config.configured_url(part),
    }
}

/// Whether `name` is one of the hub's own, as a request names it: on the list, an IP address,
/// loopback, the public URL's host or the listen address.
pub fn own(snapshot: &Snapshot, config: &HubConfig, name: &str) -> bool {
    name == "localhost"
        || name.parse::<IpAddr>().is_ok()
        || snapshot.get(name).is_some()
        || url_host(&config.public_url).as_deref() == Some(name)
        || crate::commercial::tenancy::hosts::model::normalize(&config.listen).as_deref()
            == Some(name)
}

/// Whether passkeys work on `name`: it is the relying party's domain or under it. On an IP
/// address and on names outside it, sign-in is by password (and the claim).
pub fn passkeys_on(rp_id: Option<&str>, name: &str) -> bool {
    rp_id.is_some_and(|rp_id| name == rp_id || name.ends_with(&format!(".{rp_id}")))
}

/// Where sign-in is reached from outside a request, for a link the server prints (the claim link
/// the installer and `devagotchi hub claim-link` hand over, POA&M 109): sign-in's own proven name,
/// else the app's, else the site's, else the server's IP address on the list, over HTTPS, never a
/// configured name that may point elsewhere. When the list has none of those, the install's
/// configured address, and whether it can be trusted: only when it is this machine (a hub on
/// loopback, for tests). No trailing slash.
pub fn sign_in_base(snapshot: &Snapshot, config: &HubConfig) -> (String, bool) {
    for part in [Part::Auth, Part::App, Part::Site] {
        if let Some(name) = snapshot.proven(part) {
            return (format!("https://{name}"), true);
        }
    }
    let addresses: Vec<IpAddr> = snapshot
        .entries()
        .filter(|entry| entry.kind == crate::deployment::hosts::model::NameKind::Address)
        .filter_map(|entry| entry.name.parse::<IpAddr>().ok())
        .filter(|ip| !ip.is_loopback() && !ip.is_unspecified())
        .collect();
    let address = addresses
        .iter()
        .find(|ip| ip.is_ipv4())
        .or_else(|| addresses.first());
    match address {
        Some(IpAddr::V4(ip)) => (format!("https://{ip}"), true),
        Some(IpAddr::V6(ip)) => (format!("https://[{ip}]"), true),
        None => {
            let configured = config.configured_url(Part::Auth);
            let loopback = url_host(&configured).is_some_and(|host| {
                host == "localhost"
                    || host
                        .trim_matches(|c| c == '[' || c == ']')
                        .parse::<IpAddr>()
                        .is_ok_and(|ip| ip.is_loopback())
            });
            (configured, loopback)
        }
    }
}
