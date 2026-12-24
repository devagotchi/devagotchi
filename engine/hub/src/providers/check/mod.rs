//! The call that proves a provider's credentials work (platform-foundations P3): the one its
//! catalog entry names (`devagotchi_providers::Connect`), made through the provider's API as the
//! entry names it (`super::vendor`: its origin only, no redirect, the credentials where the entry
//! carries them). What comes back is the provider's verdict in words for the operator; a refusal
//! never repeats a credential.
//!
//! SMTP and OAuth 2.0 sign-in have no call that proves them without sending mail or a person
//! signing in: they are proven when first used.

use std::collections::BTreeMap;

use devagotchi_providers::{Connect, Provider, fill};
use reqwest::Method;

use super::vendor::{Answer, Body, Vendor};

/// What a check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// The provider accepted the credentials.
    Accepted(String),
    /// The provider refused them (401 or 403, or an answer without what proves them).
    Refused(String),
    /// The provider could not be asked, or answered something else.
    Failed(String),
    /// This way of connecting is proven only when it is first used.
    Unchecked(String),
}

/// The entry's check path with its credentials filled in, split into the path and its query
/// (`/xml.response?Command=namecheap.domains.getList`), as the origin check takes them.
fn path_of(
    template: &str,
    values: &BTreeMap<String, String>,
) -> Result<(String, Vec<(String, String)>), String> {
    let filled = fill(template, values)?;
    Ok(match filled.split_once('?') {
        None => (filled, Vec::new()),
        Some((path, query)) => (
            path.to_string(),
            form_urlencoded::parse(query.as_bytes())
                .map(|(key, value)| (key.into_owned(), value.into_owned()))
                .collect(),
        ),
    })
}

/// Ask `provider` whether `values` (its credentials, by id) work. `base_override` sends the
/// call elsewhere (tests' stand-in).
pub async fn run(
    http: &reqwest::Client,
    provider: &Provider,
    values: &BTreeMap<String, String>,
    base_override: Option<&str>,
) -> Verdict {
    let name = &provider.name;
    let missing =
        |which: String| Verdict::Failed(format!("{name}: the credential {which} is missing."));
    let (method, path, query, body, (expect, limited)) = match &provider.connect {
        Connect::Api { check, .. } => {
            let (path, query) = match path_of(&check.path, values) {
                Ok(split) => split,
                Err(which) => return missing(which),
            };
            let body = match (&check.body, &check.form) {
                (Some(body), _) => match fill(body, values) {
                    Ok(body) => match serde_json::from_str(&body) {
                        Ok(json) => Body::Json(json),
                        Err(_) => Body::Text {
                            kind: "application/json",
                            text: body,
                        },
                    },
                    Err(which) => return missing(which),
                },
                (None, Some(form)) => match fill(form, values) {
                    Ok(form) => Body::Text {
                        kind: "application/x-www-form-urlencoded",
                        text: form,
                    },
                    Err(which) => return missing(which),
                },
                (None, None) => Body::Empty,
            };
            let method = Method::from_bytes(check.method.as_bytes()).unwrap_or(Method::GET);
            (
                method,
                path,
                query,
                body,
                (check.expect.as_deref(), check.limited.as_ref()),
            )
        }
        Connect::Otlp { .. } => (
            Method::POST,
            "/v1/traces".to_string(),
            Vec::new(),
            Body::Text {
                kind: "application/json",
                text: r#"{"resourceSpans":[]}"#.into(),
            },
            (None, None),
        ),
        Connect::Oidc { issuer, .. } => {
            return discovery(http, provider, issuer, values, base_override).await;
        }
        Connect::Smtp { .. } => {
            return Verdict::Unchecked(format!(
                "{name} is proven when the first mail goes out through it."
            ));
        }
        Connect::Oauth2 { .. } => {
            return Verdict::Unchecked(format!(
                "{name}'s client id and secret are proven at the first sign-in."
            ));
        }
    };
    let vendor = match Vendor::open(http.clone(), provider, values, base_override) {
        Ok(vendor) => vendor,
        Err(why) => return Verdict::Failed(why),
    };
    let query: Vec<(&str, &str)> = query
        .iter()
        .map(|(key, value)| (key.as_str(), value.as_str()))
        .collect();
    match vendor.send(method, &path, &query, body).await {
        Ok(answer) => verdict(provider, &answer, expect, limited),
        Err(_) => Verdict::Failed(format!(
            "{name} could not be reached. Try again in a moment."
        )),
    }
}

/// An OpenID Connect issuer's discovery document, which proves the issuer answers; the client's
/// id and secret are proven at the first sign-in.
async fn discovery(
    http: &reqwest::Client,
    provider: &Provider,
    issuer: &str,
    values: &BTreeMap<String, String>,
    base_override: Option<&str>,
) -> Verdict {
    let name = &provider.name;
    let issuer = match fill(issuer, values) {
        Ok(issuer) => issuer,
        Err(which) => {
            return Verdict::Failed(format!("{name}: the credential {which} is missing."));
        }
    };
    let discovery = format!(
        "{}/.well-known/openid-configuration",
        base_override.unwrap_or(&issuer).trim_end_matches('/')
    );
    match http.get(&discovery).send().await {
        Ok(answer) if answer.status().is_success() => {
            let document: serde_json::Value = answer.json().await.unwrap_or_default();
            if document.get("authorization_endpoint").is_some() {
                Verdict::Unchecked(format!(
                    "{name}'s sign-in answers; the client id and secret are proven at the first sign-in."
                ))
            } else {
                Verdict::Failed(format!(
                    "{name}: {issuer} answers no OpenID Connect discovery document."
                ))
            }
        }
        Ok(answer) => Verdict::Failed(format!(
            "{name}: {issuer} answered {} to its discovery document.",
            answer.status().as_u16()
        )),
        Err(_) => Verdict::Failed(format!("{name}: {issuer} could not be reached.")),
    }
}

/// The provider's answer to its check.
fn verdict(
    provider: &Provider,
    answer: &Answer,
    expect: Option<&str>,
    limited: Option<&devagotchi_providers::Limited>,
) -> Verdict {
    let name = &provider.name;
    let made_at = &provider.get_credentials.url;
    let status = answer.status.as_u16();
    if let Some(limited) = limited
        && status == limited.status
        && answer.text.contains(&limited.says)
    {
        return Verdict::Accepted(format!(
            "{name} knows this key, and it may only do what the hub needs of it."
        ));
    }
    if answer.status.is_success() {
        match expect {
            Some(word) if !answer.text.contains(word) => Verdict::Refused(format!(
                "{name} answered, but not with what proves these credentials. Check them at {made_at}."
            )),
            _ => Verdict::Accepted(format!("{name} accepted these credentials.")),
        }
    } else if answer.refused() {
        Verdict::Refused(format!(
            "{name} refused these credentials ({status}). Make new ones at {made_at}."
        ))
    } else {
        Verdict::Failed(format!(
            "{name} answered {status} to the check, so the credentials could not be proven."
        ))
    }
}
