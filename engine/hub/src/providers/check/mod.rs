//! The call that proves a provider's credentials work (platform-foundations P3): the one its
//! catalog entry names (`devagotchi_providers::Connect`), made with the credentials filled into
//! the entry's templates, on a client that follows no redirect, to the provider's own origin
//! only. What comes back is the provider's verdict in words for the operator; a refusal never
//! repeats a credential.
//!
//! An API's way of carrying credentials is data, except AWS Signature Version 4, which is
//! computed here ([`sigv4`]). SMTP and OAuth 2.0 sign-in have no call that proves them without
//! sending mail or a person signing in: they are proven when first used.

use std::collections::BTreeMap;

use devagotchi_providers::{Auth, Connect, Provider, fill};
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};

#[cfg(test)]
mod tests;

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

/// Ask `provider` whether `values` (its credentials, by id) work. `base_override` sends the
/// call elsewhere (tests' stand-in); `now` signs AWS calls.
pub async fn run(
    http: &reqwest::Client,
    provider: &Provider,
    values: &BTreeMap<String, String>,
    base_override: Option<&str>,
    now: u64,
) -> Verdict {
    let name = &provider.name;
    let missing =
        |which: String| Verdict::Failed(format!("{name}: the credential {which} is missing."));
    match &provider.connect {
        Connect::Api { base, auth, check } => {
            let base = match fill(base, values) {
                Ok(base) => base_override.map(str::to_string).unwrap_or(base),
                Err(which) => return missing(which),
            };
            let path = match fill(&check.path, values) {
                Ok(path) => path,
                Err(which) => return missing(which),
            };
            let mut query: Vec<(String, String)> = Vec::new();
            if let Auth::Query { params } = auth {
                for param in params {
                    match fill(&param.value, values) {
                        Ok(value) => query.push((param.name.clone(), value)),
                        Err(which) => return missing(which),
                    }
                }
            }
            let url = match crate::connections::catalog::target(&base, &path, &query) {
                Ok(url) => url,
                Err(why) => return Verdict::Failed(format!("{name}: {why}")),
            };
            let body = match (&check.body, auth) {
                (body, Auth::Body { fields }) => {
                    let mut object = match body.as_deref().map(serde_json::from_str) {
                        Some(Ok(serde_json::Value::Object(object))) => object,
                        _ => serde_json::Map::new(),
                    };
                    for field in fields {
                        match fill(&field.value, values) {
                            Ok(value) => {
                                object.insert(field.name.clone(), value.into());
                            }
                            Err(which) => return missing(which),
                        }
                    }
                    Some((
                        "application/json",
                        serde_json::Value::Object(object).to_string(),
                    ))
                }
                (Some(body), _) => match fill(body, values) {
                    Ok(body) => Some(("application/json", body)),
                    Err(which) => return missing(which),
                },
                (None, _) => match &check.form {
                    Some(form) => match fill(form, values) {
                        Ok(form) => Some(("application/x-www-form-urlencoded", form)),
                        Err(which) => return missing(which),
                    },
                    None => None,
                },
            };
            let method = reqwest::Method::from_bytes(check.method.as_bytes())
                .unwrap_or(reqwest::Method::GET);
            let mut request = http.request(method.clone(), &url);
            let mut signed_body = String::new();
            if let Some((kind, body)) = body {
                request = request
                    .header(reqwest::header::CONTENT_TYPE, kind)
                    .body(body.clone());
                signed_body = body;
            }
            request = match authorize(request, auth, values, &method, &url, &signed_body, now) {
                Ok(request) => request,
                Err(which) => return missing(which),
            };
            answer(provider, request, check.expect.as_deref()).await
        }
        Connect::Oidc { issuer, .. } => {
            let issuer = match fill(issuer, values) {
                Ok(issuer) => issuer,
                Err(which) => return missing(which),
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
        Connect::Otlp { endpoint, auth } => {
            let endpoint = match fill(endpoint, values) {
                Ok(endpoint) => base_override.map(str::to_string).unwrap_or(endpoint),
                Err(which) => return missing(which),
            };
            let url = format!("{}/v1/traces", endpoint.trim_end_matches('/'));
            let body = r#"{"resourceSpans":[]}"#;
            let mut request = http
                .post(&url)
                .header(reqwest::header::CONTENT_TYPE, "application/json")
                .body(body);
            if let Some(auth) = auth {
                request = match authorize(
                    request,
                    auth,
                    values,
                    &reqwest::Method::POST,
                    &url,
                    body,
                    now,
                ) {
                    Ok(request) => request,
                    Err(which) => return missing(which),
                };
            }
            answer(provider, request, None).await
        }
        Connect::Smtp { .. } => Verdict::Unchecked(format!(
            "{name} is proven when the first mail goes out through it."
        )),
        Connect::Oauth2 { .. } => Verdict::Unchecked(format!(
            "{name}'s client id and secret are proven at the first sign-in."
        )),
    }
}

/// `request` with the credentials as `auth` carries them.
fn authorize(
    request: reqwest::RequestBuilder,
    auth: &Auth,
    values: &BTreeMap<String, String>,
    method: &reqwest::Method,
    url: &str,
    body: &str,
    now: u64,
) -> Result<reqwest::RequestBuilder, String> {
    Ok(match auth {
        Auth::Bearer { credential } => request.bearer_auth(fill(credential, values)?),
        Auth::Headers { headers } => {
            let mut request = request;
            for header in headers {
                request = request.header(&header.name, fill(&header.value, values)?);
            }
            request
        }
        Auth::Basic { username, password } => {
            request.basic_auth(fill(username, values)?, Some(fill(password, values)?))
        }
        // Carried in the URL or the body already.
        Auth::Query { .. } | Auth::Body { .. } => request,
        Auth::AwsSigv4 {
            access_key,
            secret_key,
            region,
            service,
        } => {
            let signed = sigv4(&Sigv4 {
                method: method.as_str(),
                url,
                body,
                access_key: &fill(access_key, values)?,
                secret_key: &fill(secret_key, values)?,
                region: &fill(region, values)?,
                service,
                at: &amz_date(now),
            })?;
            request
                .header("x-amz-date", signed.date)
                .header(reqwest::header::AUTHORIZATION, signed.authorization)
        }
    })
}

/// The provider's answer to its check.
async fn answer(
    provider: &Provider,
    request: reqwest::RequestBuilder,
    expect: Option<&str>,
) -> Verdict {
    let name = &provider.name;
    let made_at = &provider.get_credentials.url;
    match request.send().await {
        Ok(answer) => {
            let status = answer.status().as_u16();
            let text = answer.text().await.unwrap_or_default();
            if (200..300).contains(&status) {
                match expect {
                    Some(word) if !text.contains(word) => Verdict::Refused(format!(
                        "{name} answered, but not with what proves these credentials. Check them at {made_at}."
                    )),
                    _ => Verdict::Accepted(format!("{name} accepted these credentials.")),
                }
            } else if matches!(status, 401 | 403) {
                Verdict::Refused(format!(
                    "{name} refused these credentials ({status}). Make new ones at {made_at}."
                ))
            } else {
                Verdict::Failed(format!(
                    "{name} answered {status} to the check, so the credentials could not be proven."
                ))
            }
        }
        Err(_) => Verdict::Failed(format!(
            "{name} could not be reached. Try again in a moment."
        )),
    }
}

/// One request to sign with AWS Signature Version 4.
pub struct Sigv4<'a> {
    pub method: &'a str,
    pub url: &'a str,
    pub body: &'a str,
    pub access_key: &'a str,
    pub secret_key: &'a str,
    pub region: &'a str,
    pub service: &'a str,
    /// `YYYYMMDDTHHMMSSZ`.
    pub at: &'a str,
}

/// The headers a signed request carries.
#[derive(Debug, PartialEq, Eq)]
pub struct Signed {
    pub date: String,
    pub authorization: String,
}

/// Sign a request with AWS Signature Version 4, over its `host` and `x-amz-date` headers
/// (AWS's "Create a signed AWS API request").
pub fn sigv4(request: &Sigv4) -> Result<Signed, String> {
    let url = reqwest::Url::parse(request.url).map_err(|error| error.to_string())?;
    let host = match url.port() {
        Some(port) => format!("{}:{port}", url.host_str().unwrap_or_default()),
        None => url.host_str().unwrap_or_default().to_string(),
    };
    let mut pairs: Vec<(String, String)> = url
        .query_pairs()
        .map(|(key, value)| (encode(&key), encode(&value)))
        .collect();
    pairs.sort();
    let query: Vec<String> = pairs.iter().map(|(k, v)| format!("{k}={v}")).collect();
    let path = if url.path().is_empty() {
        "/"
    } else {
        url.path()
    };
    let canonical = format!(
        "{}\n{path}\n{}\nhost:{host}\nx-amz-date:{}\n\nhost;x-amz-date\n{}",
        request.method,
        query.join("&"),
        request.at,
        hex::encode(Sha256::digest(request.body.as_bytes()))
    );
    let day = &request.at[..8];
    let scope = format!("{day}/{}/{}/aws4_request", request.region, request.service);
    let to_sign = format!(
        "AWS4-HMAC-SHA256\n{}\n{scope}\n{}",
        request.at,
        hex::encode(Sha256::digest(canonical.as_bytes()))
    );
    let mut key = hmac(
        format!("AWS4{}", request.secret_key).as_bytes(),
        day.as_bytes(),
    );
    for part in [request.region, request.service, "aws4_request"] {
        key = hmac(&key, part.as_bytes());
    }
    let signature = hex::encode(hmac(&key, to_sign.as_bytes()));
    Ok(Signed {
        date: request.at.to_string(),
        authorization: format!(
            "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders=host;x-amz-date, Signature={signature}",
            request.access_key
        ),
    })
}

fn hmac(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("HMAC takes any key");
    mac.update(data);
    mac.finalize().into_bytes().to_vec()
}

/// RFC 3986 encoding of a query part, as AWS signs it: unreserved characters kept.
fn encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// Unix seconds as AWS writes a request's time: `YYYYMMDDTHHMMSSZ`, from the RFC 3339 form
/// (`YYYY-MM-DDTHH:MM:SS`, any fraction after it dropped).
pub fn amz_date(secs: u64) -> String {
    let t = crate::input::service::rfc3339(secs);
    format!(
        "{}{}{}T{}{}{}Z",
        &t[0..4],
        &t[5..7],
        &t[8..10],
        &t[11..13],
        &t[14..16],
        &t[17..19]
    )
}
