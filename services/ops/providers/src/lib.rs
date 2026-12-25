//! The services a Devagotchi deployment runs on, as data: one catalog per kind (DNS, email, text
//! messages, sign-in, payments, telemetry), one JSON file per provider under
//! `catalog/<kind>/<id>.json`, one schema generated from the types here
//! (`platform/contracts/schemas/provider.v1.schema.json`). The hub's API and MCP tools, Cloud Admin's Providers
//! screen, the public site and the CLI all read this crate, so a provider is added in one file
//! and appears everywhere (platform-foundations D1). No network and no filesystem access.
//!
//! What differs between providers is a field. What cannot be a field (changing a DNS record,
//! sending through an HTTP API) is an adapter in the hub, one per provider (D2).
//!
//! `verification` says how far to trust an entry: `docs` means read from the vendor's pages on
//! that date; `ci` means a real account connected in this repository's tests.
//!
//! Beside the catalog, the registrars (`registrars/<id>.json`, [`Registrar`]): where a domain
//! is registered and where its nameservers are changed, matched from RDAP by IANA Registrar ID.

use std::collections::BTreeMap;
use std::sync::OnceLock;

mod catalog;
mod links;
mod mail;
mod model;
mod registrars;
#[cfg(test)]
mod tests;

pub use links::*;
pub use mail::*;
pub use model::*;
pub use registrars::*;

/// The schema's identifier, carried by every catalog file.
pub const SCHEMA: &str = "devagotchi.provider/v1";
/// The identifier `GET /api/v1/providers/catalog` answers with.
pub const ANSWER_SCHEMA: &str = "devagotchi.providers-catalog/v1";

/// Every provider, by kind ([`Kind::ALL`]'s order), the recommended one first, then by name.
/// A catalog file that does not read fails the repository's tests, so one that reaches here reads.
pub fn all() -> &'static [Provider] {
    static CATALOG: OnceLock<Vec<Provider>> = OnceLock::new();
    CATALOG.get_or_init(|| {
        let mut providers: Vec<Provider> = catalog::FILES
            .iter()
            .map(|(path, text)| {
                serde_json::from_str(text).unwrap_or_else(|error| panic!("{path}: {error}"))
            })
            .collect();
        providers.sort_by(|a, b| {
            (a.kind, !a.recommended, a.name.to_lowercase()).cmp(&(
                b.kind,
                !b.recommended,
                b.name.to_lowercase(),
            ))
        });
        providers
    })
}

/// One kind's providers, in the catalog's order.
pub fn of_kind(kind: Kind) -> impl Iterator<Item = &'static Provider> {
    all().iter().filter(move |provider| provider.kind == kind)
}

pub fn find(kind: Kind, id: &str) -> Option<&'static Provider> {
    of_kind(kind).find(|provider| provider.id == id)
}

/// The DNS provider whose nameservers these are, from a lookup of a domain's NS records.
pub fn dns_for_nameservers(nameservers: &[String]) -> Option<&'static Provider> {
    of_kind(Kind::Dns).find(|provider| {
        nameservers.iter().any(|server| {
            let server = server.trim_end_matches('.').to_ascii_lowercase();
            provider
                .nameservers
                .iter()
                .any(|pattern| matches(pattern, &server))
        })
    })
}

/// `pattern` against a host name, label by label: a leading `*.` stands for one or more labels,
/// and a `*` inside a label for one or more characters of that label (`ns-*.awsdns-*.com`).
pub(crate) fn matches(pattern: &str, host: &str) -> bool {
    let host: Vec<&str> = host.split('.').collect();
    let (any_before, pattern) = match pattern.strip_prefix("*.") {
        Some(rest) => (true, rest),
        None => (false, pattern),
    };
    let pattern: Vec<&str> = pattern.split('.').collect();
    let fits = if any_before {
        host.len() > pattern.len()
    } else {
        host.len() == pattern.len()
    };
    fits && pattern
        .iter()
        .rev()
        .zip(host.iter().rev())
        .all(|(want, label)| label_matches(want, label))
}

/// One label against one pattern label, where `*` is one or more characters.
fn label_matches(want: &str, label: &str) -> bool {
    match want.split_once('*') {
        None => want == label,
        Some((before, after)) => {
            label.len() > before.len() + after.len()
                && label.starts_with(before)
                && label_matches_rest(after, &label[before.len()..])
        }
    }
}

fn label_matches_rest(after: &str, rest: &str) -> bool {
    match after.split_once('*') {
        None => rest.len() > after.len() && rest.ends_with(after),
        Some((middle, tail)) => (1..rest.len()).any(|start| {
            rest[start..].starts_with(middle)
                && label_matches_rest(tail, &rest[start + middle.len()..])
        }),
    }
}

/// The names a template uses: `{api_token}` and `{prefix}.{secret}` name `api_token`, `prefix`
/// and `secret`.
pub fn placeholders(template: &str) -> Vec<&str> {
    let mut names = Vec::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let after = &rest[open + 1..];
        let Some(close) = after.find('}') else { break };
        names.push(&after[..close]);
        rest = &after[close + 1..];
    }
    names
}

/// `template` with each `{name}` replaced by its value; the error names the first one missing.
pub fn fill(template: &str, values: &BTreeMap<String, String>) -> Result<String, String> {
    let mut out = template.to_string();
    for name in placeholders(template) {
        let value = values.get(name).ok_or_else(|| name.to_string())?;
        out = out.replacen(&format!("{{{name}}}"), value, 1);
    }
    Ok(out)
}

impl Provider {
    /// The way the hub reaches it.
    pub fn via(&self) -> Via {
        match self.connect {
            Connect::Api { .. } => Via::Api,
            Connect::Smtp { .. } => Via::Smtp,
            Connect::Oidc { .. } => Via::Oidc,
            Connect::Oauth2 { .. } => Via::Oauth2,
            Connect::Otlp { .. } => Via::Otlp,
        }
    }

    /// An SMTP entry whose server is the vendor's own (its host names no credential).
    pub fn preset(&self) -> bool {
        matches!(&self.connect, Connect::Smtp { host, .. } if placeholders(host).is_empty())
    }

    /// Every template in its way of connecting, to check the names they use.
    pub fn templates(&self) -> Vec<&str> {
        let mut out: Vec<&str> = Vec::new();
        match &self.connect {
            Connect::Api { base, auth, check } => {
                out.push(base);
                auth_templates(auth, &mut out);
                out.push(&check.path);
                out.extend(check.body.as_deref());
                out.extend(check.form.as_deref());
            }
            Connect::Smtp {
                host,
                port,
                tls,
                username,
                password,
                certificate,
            } => {
                out.extend([host.as_str(), username, password]);
                out.extend(certificate.as_deref());
                if let Port::From(template) = port {
                    out.push(template);
                }
                if let Security::From(template) = tls {
                    out.push(template);
                }
            }
            Connect::Oidc { issuer, .. } => out.push(issuer),
            Connect::Oauth2 { .. } => {}
            Connect::Otlp { endpoint, auth } => {
                out.push(endpoint);
                if let Some(auth) = auth {
                    auth_templates(auth, &mut out);
                }
            }
        }
        out
    }

    /// The entry as the API and the UI show it: no template, no endpoint.
    pub fn entry(&self) -> ProviderEntry {
        ProviderEntry {
            id: self.id.clone(),
            kind: self.kind,
            name: self.name.clone(),
            vendor: self.vendor.clone(),
            summary: self.summary.clone(),
            recommended: self.recommended,
            website: self.website.clone(),
            pricing: self.pricing.clone(),
            requirements: self.requirements.clone(),
            credentials: self.credentials.clone(),
            get_credentials: self.get_credentials.clone(),
            links: self.links.clone(),
            via: self.via(),
            preset: self.preset(),
            nameservers: self.nameservers.clone(),
            domain_records: self.domain_records.clone(),
            proof: self.verification.level,
            checked_on: self.verification.on.clone(),
            docs: self.verification.docs.clone(),
            gaps: self.verification.gaps.clone(),
        }
    }
}

fn auth_templates<'a>(auth: &'a Auth, out: &mut Vec<&'a str>) {
    match auth {
        Auth::Bearer { credential } => out.push(credential),
        Auth::Headers { headers } => out.extend(headers.iter().map(|f| f.value.as_str())),
        Auth::Basic { username, password } => out.extend([username.as_str(), password]),
        Auth::Query { params } => out.extend(params.iter().map(|f| f.value.as_str())),
        Auth::Body { fields } => out.extend(fields.iter().map(|f| f.value.as_str())),
        Auth::AwsSigv4 {
            access_key,
            secret_key,
            region,
            ..
        } => out.extend([access_key.as_str(), secret_key, region]),
        Auth::Oauth2Token {
            token_path, grant, ..
        } => {
            out.push(token_path);
            match grant {
                Grant::ClientCredentials {
                    client_id,
                    client_secret,
                    ..
                } => out.extend([client_id.as_str(), client_secret]),
                Grant::JwtBearer { key, .. } => out.push(key),
            }
        }
    }
}

/// Every kind's catalog, as `GET /api/v1/providers/catalog` answers it.
pub fn answer() -> CatalogAnswer {
    CatalogAnswer {
        schema: ANSWER_SCHEMA.to_string(),
        kinds: Kind::ALL
            .into_iter()
            .map(|kind| KindCatalog {
                kind,
                label: kind.label().to_string(),
                providers: of_kind(kind).map(Provider::entry).collect(),
            })
            .collect(),
    }
}

/// The JSON Schema every catalog file follows.
pub fn schema() -> serde_json::Value {
    serde_json::to_value(schemars::schema_for!(Provider)).expect("provider schema")
}
