//! An ID token, checked as OpenID Connect Core 1.0 §3.1.3.7 asks
//! (https://openid.net/specs/openid-connect-core-1_0.html#IDTokenValidation), and where an
//! issuer's signing keys may come from.
//!
//! - A sign-in's ID token ([`proven`], `identity/web/providers.rs`) comes straight from the
//!   provider's token endpoint over TLS, so its signature is left to TLS (§3.1.3.7 item 6; the
//!   identity pattern's P6). Every other item is checked: it is signed with an algorithm the provider's
//!   discovery lists and never `none`; `iss` is the issuer; `aud` names this client; `azp`, when
//!   present, is this client, and is present when `aud` names several; `exp` is not past, `nbf`
//!   not ahead, and `iat` falls between the sign-in's start and now, each within [`LEEWAY_SECS`];
//!   `nonce` is this sign-in's.
//! - A bearer JWT's keys ([`discovered_keys`], `identity/auth.rs`): the issuer's discovery,
//!   asked without following a redirect, must name itself and a key set on its own origin.

use serde::Deserialize;
use serde_json::Value;

use crate::identity::accounts::identities::Proven;

/// The clock skew allowed either way on `exp`, `nbf` and `iat`.
pub(crate) const LEEWAY_SECS: u64 = 60;
/// The signing algorithm of a provider whose discovery lists none (Core §3.1.3.7 item 7).
pub(crate) const DEFAULT_ALGORITHM: &str = "RS256";

/// What a sign-in expects of its ID token.
pub(crate) struct Expected<'a> {
    pub issuer: &'a str,
    pub client_id: &'a str,
    pub nonce: &'a str,
    /// The provider's `id_token_signing_alg_values_supported`.
    pub algorithms: &'a [String],
    /// When the sign-in started, and now, in Unix seconds.
    pub started: u64,
    pub now: u64,
}

/// The algorithms a provider's discovery lists, or the default when it lists none.
pub(crate) fn algorithms(listed: Option<Vec<String>>) -> Vec<String> {
    listed
        .filter(|listed| !listed.is_empty())
        .unwrap_or_else(|| vec![DEFAULT_ALGORITHM.to_string()])
}

/// Who a sign-in's ID token proves, once every check passes; the refusal says which failed.
pub(crate) fn proven(
    provider: &str,
    id_token: &str,
    expected: &Expected,
) -> Result<Proven, String> {
    let claims = claims(id_token, expected)?;
    let subject = claims["sub"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or("the ID token names nobody")?;
    let verified = matches!(&claims["email_verified"], Value::Bool(true))
        || claims["email_verified"].as_str() == Some("true");
    Ok(Proven {
        provider: provider.to_string(),
        subject: subject.to_string(),
        verified_email: claims["email"]
            .as_str()
            .filter(|_| verified)
            .map(str::to_string),
        name: claims["name"].as_str().map(str::to_string),
    })
}

/// The ID token's claims, every check of the module's first item passed.
pub(crate) fn claims(id_token: &str, expected: &Expected) -> Result<Value, String> {
    let parts: Vec<&str> = id_token.split('.').collect();
    let [header, payload, _signature] = parts[..] else {
        return Err("the ID token is not a signed JWT".into());
    };
    let header = segment(header).ok_or("the ID token's header is not base64url JSON")?;
    let algorithm = header["alg"].as_str().unwrap_or_default();
    if algorithm.is_empty() || algorithm.eq_ignore_ascii_case("none") {
        return Err("the ID token is not signed".into());
    }
    if !expected.algorithms.iter().any(|listed| listed == algorithm) {
        return Err(format!(
            "the ID token is signed with {algorithm}, which the provider does not list"
        ));
    }
    let claims = segment(payload).ok_or("the ID token's payload is not base64url JSON")?;
    if claims["iss"].as_str().map(|iss| iss.trim_end_matches('/')) != Some(expected.issuer) {
        return Err("the ID token is from another issuer".into());
    }
    let audiences: Vec<&str> = match &claims["aud"] {
        Value::String(aud) => vec![aud.as_str()],
        Value::Array(auds) => auds
            .iter()
            .map(|a| a.as_str().unwrap_or_default())
            .collect(),
        _ => Vec::new(),
    };
    if !audiences.contains(&expected.client_id) {
        return Err("the ID token is for another client".into());
    }
    match claims.get("azp") {
        Some(azp) if azp.as_str() != Some(expected.client_id) => {
            return Err("the ID token was issued to another client".into());
        }
        None if audiences.len() > 1 => {
            return Err("the ID token names several audiences and no authorized party".into());
        }
        _ => {}
    }
    let (now, started) = (expected.now, expected.started);
    let expires = seconds(&claims["exp"]).ok_or("the ID token has no expiry")?;
    if expires.saturating_add(LEEWAY_SECS) < now {
        return Err("the ID token has expired".into());
    }
    if let Some(not_before) = claims.get("nbf") {
        let not_before = seconds(not_before).ok_or("the ID token's nbf is not a time")?;
        if not_before > now.saturating_add(LEEWAY_SECS) {
            return Err("the ID token is not valid yet".into());
        }
    }
    let issued = seconds(&claims["iat"]).ok_or("the ID token has no issue time")?;
    if issued.saturating_add(LEEWAY_SECS) < started || issued > now.saturating_add(LEEWAY_SECS) {
        return Err("the ID token was not issued during this sign-in".into());
    }
    if claims["nonce"].as_str() != Some(expected.nonce) {
        return Err("the ID token is for another sign-in".into());
    }
    Ok(claims)
}

/// One JWT segment, base64url JSON.
fn segment(text: &str) -> Option<Value> {
    use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
    let bytes = URL_SAFE_NO_PAD.decode(text.trim_end_matches('=')).ok()?;
    serde_json::from_slice::<Value>(&bytes)
        .ok()
        .filter(Value::is_object)
}

/// A NumericDate (RFC 7519 §2): seconds since the epoch, whole or not.
fn seconds(value: &Value) -> Option<u64> {
    value.as_u64().or_else(|| {
        value
            .as_f64()
            .filter(|n| n.is_finite() && *n >= 0.0)
            .map(|n| n as u64)
    })
}

/// The issuer as its discovery states it, and its key set's address: asked with `http`, which
/// follows no redirect, and refused unless it answers 200, names `issuer`, and keeps its keys
/// on its own origin.
pub(crate) async fn discovered_keys(
    http: &reqwest::Client,
    issuer: &str,
) -> Result<(String, String), String> {
    #[derive(Deserialize)]
    struct Discovery {
        issuer: String,
        jwks_uri: String,
    }
    let url = format!(
        "{}/.well-known/openid-configuration",
        issuer.trim_end_matches('/')
    );
    let response = http
        .get(&url)
        .send()
        .await
        .map_err(|error| format!("discovery {url}: {error}"))?;
    let status = response.status();
    if status != reqwest::StatusCode::OK {
        return Err(format!("discovery {url}: answered {status}"));
    }
    let found: Discovery = response
        .json()
        .await
        .map_err(|error| format!("discovery {url}: {error}"))?;
    if found.issuer.trim_end_matches('/') != issuer.trim_end_matches('/') {
        return Err(format!(
            "issuer mismatch: configured {issuer}, discovery says {}",
            found.issuer
        ));
    }
    if !same_origin(issuer, &found.jwks_uri) {
        return Err(format!(
            "discovery {url}: its jwks_uri {} is not on the issuer's own origin",
            found.jwks_uri
        ));
    }
    Ok((found.issuer, found.jwks_uri))
}

/// Whether `url` is on `issuer`'s origin (scheme, host and port), and that origin is https or
/// plain http on loopback.
pub(crate) fn same_origin(issuer: &str, url: &str) -> bool {
    let (Ok(issuer), Ok(url)) = (reqwest::Url::parse(issuer), reqwest::Url::parse(url)) else {
        return false;
    };
    let secure = match issuer.scheme() {
        "https" => true,
        "http" => issuer.host_str().is_some_and(|host| {
            host == "localhost"
                || host
                    .trim_start_matches('[')
                    .trim_end_matches(']')
                    .parse::<std::net::IpAddr>()
                    .is_ok_and(|ip| ip.is_loopback())
        }),
        _ => false,
    };
    secure && issuer.origin() == url.origin()
}
