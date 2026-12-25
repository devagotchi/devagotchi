//! AWS Signature Version 4: what Amazon's APIs take for a request's signature (Route 53, SES),
//! over the request's `content-type`, `host` and `x-amz-date`.

use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};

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
pub fn sign(request: &Sigv4) -> Result<Signed, String> {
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
pub(super) fn encode(text: &str) -> String {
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
    let t = crate::agenticff::input::service::rfc3339(secs);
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
