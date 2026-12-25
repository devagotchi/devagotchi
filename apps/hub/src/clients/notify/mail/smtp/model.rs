//! A mail server and its login, as the hub reads them: from an SMTP entry of the catalog with an
//! account's credentials, or from the install's URL (`auth.email`); checked (a host, a port, no TLS
//! only to loopback), its password never printed, and a certificate the operator gave read as DER.
//! No IO here.

use std::collections::BTreeMap;
use std::net::IpAddr;

use base64::{Engine, engine::general_purpose::STANDARD};
use devagotchi_providers::{Connect, Port, Provider, Security, Tls, fill, placeholders};

use crate::clients::notify::mail::model::{Failure, MailError};

/// A mail server and the login it takes. Holds the password: never printed (its `Debug` leaves
/// it out).
#[derive(Clone, PartialEq, Eq)]
pub struct Server {
    pub host: String,
    pub port: u16,
    pub tls: Tls,
    pub username: Option<String>,
    pub password: Option<String>,
    /// The one certificate (DER) the server's must chain to, when the operator gave one.
    pub trusted: Option<Vec<u8>>,
}

impl std::fmt::Debug for Server {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Server({})", describe(self))
    }
}

/// Whether `host` is this machine's own loopback.
pub fn loopback(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost")
        || host
            .trim_start_matches('[')
            .trim_end_matches(']')
            .parse::<IpAddr>()
            .is_ok_and(|ip| ip.is_loopback())
}

fn tls_name(tls: Tls) -> &'static str {
    match tls {
        Tls::Starttls => "STARTTLS",
        Tls::Implicit => "TLS",
        Tls::None => "no TLS, this machine only",
    }
}

pub(super) fn describe(server: &Server) -> String {
    format!(
        "{}:{}, {}{}{}",
        server.host,
        server.port,
        tls_name(server.tls),
        if server.trusted.is_some() {
            ", its own certificate"
        } else {
            ""
        },
        server
            .username
            .as_deref()
            .map(|user| format!(", signed in as {user}"))
            .unwrap_or_default()
    )
}

fn invalid(message: impl Into<String>) -> MailError {
    MailError::new(Failure::Invalid, message)
}

/// A certificate as the operator pasted it (PEM, its lines joined or not), as DER.
pub fn certificate_of(text: &str) -> Result<Vec<u8>, MailError> {
    let refused = || {
        invalid(
            "The certificate is the server's PEM: -----BEGIN CERTIFICATE----- … -----END CERTIFICATE-----.",
        )
    };
    let body = text
        .trim()
        .strip_prefix("-----BEGIN CERTIFICATE-----")
        .and_then(|rest| rest.trim_end().strip_suffix("-----END CERTIFICATE-----"))
        .ok_or_else(refused)?;
    let joined: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    STANDARD
        .decode(joined)
        .ok()
        .filter(|der| !der.is_empty())
        .ok_or_else(refused)
}

impl Server {
    /// A server checked: a host name, a port, and no TLS only to loopback.
    fn checked(self) -> Result<Self, MailError> {
        if self.host.is_empty()
            || self.host.len() > 253
            || self
                .host
                .chars()
                .any(|c| c.is_whitespace() || c.is_control() || "/@?#".contains(c))
        {
            return Err(invalid(
                "The mail server's host is a name like smtp.example.com.",
            ));
        }
        if self.port == 0 {
            return Err(invalid("The mail server's port is 1 to 65535."));
        }
        if self.tls == Tls::None && !loopback(&self.host) {
            return Err(invalid(
                "Mail goes without TLS only to this machine's own loopback; choose STARTTLS (587) or TLS (465).",
            ));
        }
        Ok(self)
    }

    /// An SMTP entry's server with an account's credentials (by the entry's ids): its templates
    /// filled, a credential left out read as its default, or as empty when it is optional, so a
    /// username left empty signs in as nobody.
    pub fn from_entry(
        provider: &Provider,
        credentials: &BTreeMap<String, String>,
    ) -> Result<Self, MailError> {
        let Connect::Smtp {
            host,
            port,
            tls,
            username,
            password,
            certificate,
        } = &provider.connect
        else {
            return Err(invalid(format!(
                "{} is not reached over SMTP.",
                provider.name
            )));
        };
        let mut values: BTreeMap<String, String> = credentials
            .iter()
            .filter(|(_, value)| !value.trim().is_empty())
            .map(|(id, value)| (id.clone(), value.trim().to_string()))
            .collect();
        for credential in &provider.credentials {
            if values.contains_key(&credential.id) {
                continue;
            }
            match (&credential.default, credential.optional) {
                (Some(default), _) => {
                    values.insert(credential.id.clone(), default.clone());
                }
                (None, true) => {
                    values.insert(credential.id.clone(), String::new());
                }
                (None, false) => {}
            }
        }
        let filled = |template: &str| {
            fill(template, &values).map_err(|which| {
                invalid(format!(
                    "{} needs its {which}: connect it again.",
                    provider.name
                ))
            })
        };
        let port = match port {
            Port::Fixed(port) => *port,
            Port::From(template) => filled(template)?
                .trim()
                .parse::<u16>()
                .map_err(|_| invalid("The mail server's port is a number, like 587 or 465."))?,
        };
        let tls = match tls {
            Security::Fixed(tls) => *tls,
            Security::From(template) => Tls::parse(&filled(template)?).ok_or_else(|| {
                invalid("The mail server's security is STARTTLS, TLS, or none (this machine only).")
            })?,
        };
        let some = |text: String| Some(text).filter(|text| !text.is_empty());
        let username = some(filled(username)?);
        // A password naming only credentials that were left out is no password.
        let password = some(filled(password)?).filter(|_| {
            placeholders(password)
                .iter()
                .all(|name| values.get(*name).is_some_and(|value| !value.is_empty()))
        });
        let trusted = match certificate {
            Some(template) => match some(filled(template)?) {
                Some(pem) => Some(certificate_of(&pem)?),
                None => None,
            },
            None => None,
        };
        Server {
            host: filled(host)?.trim().to_ascii_lowercase(),
            port,
            tls,
            username,
            password,
            trusted,
        }
        .checked()
    }

    /// The install's server (`auth.email`): `smtps://user@host[:465]` (TLS from the first byte),
    /// `smtp://user@host[:587]` (STARTTLS, required) or `smtp://host:port?tls=none` (loopback
    /// only). A password in the URL is refused: it comes from the secret store, as `password`.
    pub fn from_url(url: &str, password: Option<String>) -> Result<Self, String> {
        let url = url.trim();
        let (scheme, rest) = url
            .split_once("://")
            .ok_or("the SMTP URL is smtps://user@host:465 or smtp://user@host:587")?;
        let (authority, query) = rest.split_once('?').unwrap_or((rest, ""));
        let authority = authority.trim_end_matches('/');
        let (user, hostport) = match authority.rsplit_once('@') {
            Some((user, hostport)) => (Some(user), hostport),
            None => (None, authority),
        };
        if user.is_some_and(|user| user.contains(':')) {
            return Err(
                "the SMTP URL must not carry a password; set password_env from the secret store"
                    .into(),
            );
        }
        let user = user
            .map(|user| {
                percent_encoding::percent_decode_str(user)
                    .decode_utf8_lossy()
                    .into_owned()
            })
            .filter(|user| !user.is_empty());
        let (host, port) = match hostport.rsplit_once(':') {
            Some((host, port)) if !host.ends_with(']') || hostport.starts_with('[') => (
                host.trim_start_matches('[').trim_end_matches(']'),
                Some(
                    port.parse::<u16>()
                        .map_err(|_| "the SMTP port is a number")?,
                ),
            ),
            _ => (hostport.trim_start_matches('[').trim_end_matches(']'), None),
        };
        if host.is_empty() || host.chars().any(|c| c.is_whitespace() || c == '/') {
            return Err("the SMTP URL names no host".into());
        }
        let tls = match (scheme, query) {
            ("smtps", "") => Tls::Implicit,
            ("smtp", "") => Tls::Starttls,
            ("smtp", "tls=none") if loopback(host) => Tls::None,
            ("smtp", "tls=none") => {
                return Err("SMTP without TLS goes only to this machine's loopback".into());
            }
            _ => return Err("the SMTP URL is smtps://… or smtp://…".into()),
        };
        Server {
            host: host.to_ascii_lowercase(),
            port: port.unwrap_or(if tls == Tls::Implicit { 465 } else { 587 }),
            tls,
            username: user,
            password: password.filter(|password| !password.is_empty()),
            trusted: None,
        }
        .checked()
        .map_err(|error| error.message)
    }
}
