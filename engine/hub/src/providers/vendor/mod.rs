//! A provider's API as its catalog entry names it: the one way the hub calls a vendor
//! (`.ai/ops/patterns/integration.md`). Every call goes to the entry's base (or a test's stand-in)
//! and nowhere else (`connections::catalog::target`, the origin check), on a client that follows
//! no redirect, with the credentials carried as the entry's `auth` says (a bearer token, headers,
//! HTTP Basic, query parameters, fields of the JSON body, AWS Signature Version 4, computed
//! here, or an OAuth 2.0 token asked of the vendor's token endpoint first, `token`). A
//! throttled call is tried again after the vendor's wait, at most [`MAX_ATTEMPTS`] times and
//! never longer than [`MAX_WAIT`] a wait. What comes back is the vendor's answer as it
//! is; what it means is the adapter's (a DNS zone, a check). No secret credential is in any error
//! this gives, and [`Vendor::scrub`] takes them out of a vendor's words before an adapter
//! repeats them.
//!
//! # Owns
//!
//! Nothing.
//!
//! # Serves
//!
//! [`Vendor`], to the providers' check (`super::check`) and every adapter (`crate::dns::zone`).
//!
//! # Settings
//!
//! None: the entry and its credentials are the caller's.
//!
//! # Depends on
//!
//! `devagotchi-providers` (the entry's base, auth and templates), `connections::catalog`
//! (`target`, `redact`), `reqwest`, `hmac` and `sha2` for the signature; `ops::observe`, which
//! times each call (`http.client.request.duration`).

use std::collections::BTreeMap;
use std::time::Duration;

use devagotchi_providers::{Auth, Connect, Provider, fill};
use hmac::{Hmac, KeyInit, Mac};
use reqwest::{Method, StatusCode};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::connections::catalog::{redact, target};

#[cfg(test)]
mod tests;
pub mod token;

/// How long one call may take.
pub const TIMEOUT: Duration = Duration::from_secs(20);
/// How many times a throttled call is sent, the first included.
pub const MAX_ATTEMPTS: u32 = 3;
/// The longest the hub waits before trying a throttled call again, whatever the vendor asks.
pub const MAX_WAIT: Duration = Duration::from_secs(5);
/// The wait before trying again when the vendor names none, times the attempt.
pub const BACKOFF: Duration = Duration::from_millis(250);

/// The client every vendor call is made on: a deadline, and no redirect (one could carry a
/// credential to another host).
pub fn client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .timeout(TIMEOUT)
        .redirect(reqwest::redirect::Policy::none())
        .user_agent("hub")
        .build()
        .map_err(|error| error.to_string())
}

/// A call's body.
pub enum Body {
    Empty,
    /// JSON; the entry's body credentials (`Auth::Body`) are added to it.
    Json(Value),
    /// Text of a type (`application/xml`, `application/x-www-form-urlencoded`).
    Text {
        kind: &'static str,
        text: String,
    },
}

/// The vendor's answer, as it came.
#[derive(Debug, Clone)]
pub struct Answer {
    pub status: StatusCode,
    pub text: String,
    /// Its headers: where a vendor says what its body does not (SendGrid's `X-Message-ID`,
    /// AWS's `x-amzn-ErrorType`).
    pub headers: reqwest::header::HeaderMap,
}

impl Answer {
    /// The answer as JSON; `null` when it is not.
    pub fn json(&self) -> Value {
        serde_json::from_str(&self.text).unwrap_or(Value::Null)
    }

    /// A header's value, as text.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|value| value.to_str().ok())
    }

    /// 401 or 403: the vendor refused the credentials, or they may not do this.
    pub fn refused(&self) -> bool {
        matches!(
            self.status,
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN
        )
    }
}

/// A vendor's API, as one set of credentials reaches it. Holds them: never printed (no
/// `Debug`).
pub struct Vendor {
    http: reqwest::Client,
    name: String,
    base: String,
    /// None: an OTLP collector of the operator's own, which takes no credentials.
    auth: Option<Auth>,
    values: BTreeMap<String, String>,
    /// The values of the entry's secret credentials, taken out of every vendor's words.
    secrets: Vec<String>,
    /// Whether an answer says the vendor is throttling the caller; 429 unless the adapter says.
    throttled: fn(&Answer) -> bool,
    /// Where the token endpoint is asked instead of the entry's (a test's stand-in), and the
    /// token in use (`Auth::Oauth2Token`, `token`).
    token_base: Option<String>,
    token: token::Kept,
}

fn too_many(answer: &Answer) -> bool {
    answer.status == StatusCode::TOO_MANY_REQUESTS
}

impl Vendor {
    /// `provider`'s API at its entry's base (an OTLP entry's endpoint), or at `base`, a test's
    /// stand-in, with `values` (its credentials, by id). Refused when the entry is reached
    /// another way (SMTP, sign-in) or a credential it names is missing.
    pub fn open(
        http: reqwest::Client,
        provider: &Provider,
        values: &BTreeMap<String, String>,
        base: Option<&str>,
    ) -> Result<Self, String> {
        let (entry_base, auth) = match &provider.connect {
            Connect::Api { base, auth, .. } => (base, Some(auth.clone())),
            Connect::Otlp { endpoint, auth } => (endpoint, auth.clone()),
            Connect::Smtp { .. } | Connect::Oidc { .. } | Connect::Oauth2 { .. } => {
                return Err(format!(
                    "The catalog's {} entry names no HTTP API.",
                    provider.name
                ));
            }
        };
        for template in provider.templates() {
            fill(template, values).map_err(|which| {
                format!(
                    "The {} account has no {which}: connect it again.",
                    provider.name
                )
            })?;
        }
        let filled = fill(entry_base, values).unwrap_or_default();
        let secrets = provider
            .credentials
            .iter()
            .filter(|credential| credential.secret)
            .filter_map(|credential| values.get(&credential.id).cloned())
            .collect();
        Ok(Self {
            http,
            name: provider.name.clone(),
            base: base
                .map(str::to_string)
                .unwrap_or(filled)
                .trim_end_matches('/')
                .to_string(),
            auth,
            values: values.clone(),
            secrets,
            throttled: too_many,
            token_base: base.map(|base| base.trim_end_matches('/').to_string()),
            token: token::Kept::default(),
        })
    }

    /// Answers `throttled` says are throttling are tried again too (a vendor that throttles with
    /// a 400 of its own words).
    pub fn throttled_when(mut self, throttled: fn(&Answer) -> bool) -> Self {
        self.throttled = throttled;
        self
    }

    /// The provider's name, for the words around an answer.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// `text` with every secret credential taken out.
    pub fn scrub(&self, text: &str) -> String {
        self.secrets
            .iter()
            .cloned()
            .chain(self.token.now())
            .fold(text.to_string(), |text, secret| redact(&text, &secret))
    }

    /// One call: `method` to `path` (with `query`) on the vendor's origin, the credentials as the
    /// entry carries them, tried again while the vendor throttles it. The error, in words, is that
    /// the vendor could not be reached.
    pub async fn send(
        &self,
        method: Method,
        path: &str,
        query: &[(&str, &str)],
        body: Body,
    ) -> Result<Answer, String> {
        let mut pairs: Vec<(String, String)> = query
            .iter()
            .map(|(key, value)| (key.to_string(), value.to_string()))
            .collect();
        if let Some(Auth::Query { params }) = &self.auth {
            for param in params {
                pairs.push((param.name.clone(), self.filled(&param.value)?));
            }
        }
        let url =
            target(&self.base, path, &pairs).map_err(|why| format!("{}: {why}", self.name))?;
        let body = self.body(body)?;
        if let Err(refused) = self.exchange().await? {
            return Ok(refused);
        }
        let mut attempt = 1;
        loop {
            let (answer, retry_after) = self.once(&method, &url, &body).await?;
            if attempt >= MAX_ATTEMPTS || !(self.throttled)(&answer) {
                return Ok(answer);
            }
            let wait = retry_after
                .map(|seconds| Duration::from_secs(seconds).min(MAX_WAIT))
                .unwrap_or(BACKOFF * attempt);
            tokio::time::sleep(wait).await;
            attempt += 1;
        }
    }

    /// The call sent once: the answer and the seconds its `Retry-After` asks for.
    async fn once(
        &self,
        method: &Method,
        url: &str,
        body: &Option<(&'static str, String)>,
    ) -> Result<(Answer, Option<u64>), String> {
        let mut request = self.http.request(method.clone(), url);
        let (mut signed, mut kind_signed) = ("", None);
        if let Some((kind, text)) = body {
            request = request
                .header(reqwest::header::CONTENT_TYPE, *kind)
                .body(text.clone());
            signed = text;
            kind_signed = Some(*kind);
        }
        request = self.authorize(request, method, url, (signed, kind_signed))?;
        // Measured here, once for every vendor call (`ops::observe`): by the vendor's host, which
        // is the catalog entry's, and the status or that it was not reached.
        let host = reqwest::Url::parse(url)
            .ok()
            .and_then(|url| url.host_str().map(str::to_string))
            .unwrap_or_default();
        let started = std::time::Instant::now();
        let sent = request.send().await;
        let seconds = started.elapsed().as_secs_f64();
        crate::ops::observe::service::http_client(
            seconds,
            &host,
            sent.as_ref()
                .ok()
                .map(|response| response.status().as_u16()),
        );
        let response = sent.map_err(|error| {
            self.scrub(&format!(
                "{} could not be reached: {}",
                self.name,
                error.without_url()
            ))
        })?;
        let status = response.status();
        let retry_after = response
            .headers()
            .get(reqwest::header::RETRY_AFTER)
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.trim().parse::<u64>().ok());
        let headers = response.headers().clone();
        let text = response.text().await.unwrap_or_default();
        Ok((
            Answer {
                status,
                text,
                headers,
            },
            retry_after,
        ))
    }

    /// `template` with the account's credentials in it (an adapter's path that names one, as
    /// Mailgun's names its domain).
    pub fn filled(&self, template: &str) -> Result<String, String> {
        fill(template, &self.values).map_err(|which| {
            format!(
                "The {} account has no {which}: connect it again.",
                self.name
            )
        })
    }

    /// The body as sent: JSON with the entry's body credentials in it.
    fn body(&self, body: Body) -> Result<Option<(&'static str, String)>, String> {
        let fields = match &self.auth {
            Some(Auth::Body { fields }) => fields.as_slice(),
            _ => &[],
        };
        Ok(match body {
            Body::Text { kind, text } => Some((kind, text)),
            Body::Empty if fields.is_empty() => None,
            Body::Json(value) if fields.is_empty() => Some(("application/json", value.to_string())),
            Body::Empty | Body::Json(Value::Object(_)) => {
                let mut object = match body {
                    Body::Json(Value::Object(object)) => object,
                    _ => serde_json::Map::new(),
                };
                for field in fields {
                    object.insert(field.name.clone(), self.filled(&field.value)?.into());
                }
                Some(("application/json", Value::Object(object).to_string()))
            }
            Body::Json(_) => {
                return Err(format!(
                    "{}: its credentials go in a JSON object, and this call's body is not one.",
                    self.name
                ));
            }
        })
    }

    /// `request` with the credentials as the entry's `auth` carries them; `body` is what it
    /// sends, and its type.
    fn authorize(
        &self,
        request: reqwest::RequestBuilder,
        method: &Method,
        url: &str,
        (body, content_type): (&str, Option<&str>),
    ) -> Result<reqwest::RequestBuilder, String> {
        let Some(auth) = &self.auth else {
            return Ok(request);
        };
        Ok(match auth {
            Auth::Bearer { credential } => request.bearer_auth(self.filled(credential)?),
            Auth::Headers { headers } => {
                let mut request = request;
                for header in headers {
                    request = request.header(&header.name, self.filled(&header.value)?);
                }
                request
            }
            Auth::Basic { username, password } => {
                request.basic_auth(self.filled(username)?, Some(self.filled(password)?))
            }
            // In the URL or the body already.
            Auth::Query { .. } | Auth::Body { .. } => request,
            // Asked for before the call (`token`).
            Auth::Oauth2Token { .. } => request.bearer_auth(
                self.token
                    .now()
                    .ok_or_else(|| format!("{} gave no token to call it with.", self.name))?,
            ),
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
                    content_type,
                    access_key: &self.filled(access_key)?,
                    secret_key: &self.filled(secret_key)?,
                    region: &self.filled(region)?,
                    service,
                    at: &amz_date(crate::machines::now_secs()),
                })?;
                request
                    .header("x-amz-date", signed.date)
                    .header(reqwest::header::AUTHORIZATION, signed.authorization)
            }
        })
    }
}

/// One request to sign with AWS Signature Version 4.
pub struct Sigv4<'a> {
    pub method: &'a str,
    pub url: &'a str,
    pub body: &'a str,
    /// The body's `Content-Type`, signed when the request carries one (AWS: "If the
    /// Content-Type header is present in the request, you must add it to the CanonicalHeaders
    /// list").
    pub content_type: Option<&'a str>,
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

/// Sign a request with AWS Signature Version 4, over its `content-type` (when it has one),
/// `host` and `x-amz-date` headers (AWS's "Create a signed AWS API request",
/// https://docs.aws.amazon.com/IAM/latest/UserGuide/create-signed-request.html).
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
    let (typed, signed_headers) = match request.content_type {
        Some(kind) => (
            format!("content-type:{}\n", kind.trim()),
            "content-type;host;x-amz-date",
        ),
        None => (String::new(), "host;x-amz-date"),
    };
    let canonical = format!(
        "{}\n{path}\n{}\n{typed}host:{host}\nx-amz-date:{}\n\n{signed_headers}\n{}",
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
            "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={signed_headers}, Signature={signature}",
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
