//! An OAuth 2.0 access token for a vendor whose API takes one (`Auth::Oauth2Token`): asked of the
//! vendor's token endpoint before the first call (RFC 6749 §4.4, client credentials, as Azure's
//! Microsoft identity platform and OVHcloud's service accounts take them; RFC 7523 §2.1, a JWT
//! bearer assertion signed RS256 with a service account's key, as Google's OAuth 2.0 server takes
//! it), kept until a minute before its `expires_in` (§5.1), and sent as a bearer token. The token
//! endpoint is the entry's `token_base` and nowhere else, through the same origin check as every
//! call (`connections::catalog::target`); a test's stand-in base takes it too. A refusal there
//! (RFC 6749 §5.2: `invalid_client`, `invalid_grant`, `unauthorized_client`) is the call's
//! answer, as the vendor gave it, for the adapter to say in its words ([`refused`]). The token
//! is a secret: never in an error, and taken out of every vendor's words (`Vendor::scrub`).
//!
//! # Owns
//!
//! The token in use, in memory, per opened vendor.
//!
//! # Serves
//!
//! [`Kept`] and `Vendor::exchange`, to `super` (`Vendor::send`); [`refused`], to the adapters.
//!
//! # Settings
//!
//! None: the entry and its credentials are the caller's.
//!
//! # Depends on
//!
//! `jsonwebtoken` (RS256, with aws-lc-rs), `form_urlencoded`, `connections::catalog::target`.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use devagotchi_providers::{Auth, Grant};
use reqwest::StatusCode;
use serde_json::Value;

use super::{Answer, Vendor};
use crate::connections::catalog::target;

/// How long before its end a token is asked for again.
const EARLY: Duration = Duration::from_secs(60);
/// How long a signed assertion lasts (Google's most: an hour).
const ASSERTION: u64 = 3600;

/// The token in use and when to ask for another.
#[derive(Default)]
pub(crate) struct Kept(Mutex<Option<(String, Instant)>>);

impl Kept {
    /// The token, while it is good.
    pub(crate) fn now(&self) -> Option<String> {
        self.0
            .lock()
            .expect("token lock")
            .as_ref()
            .filter(|(_, until)| Instant::now() < *until)
            .map(|(token, _)| token.clone())
    }

    fn keep(&self, token: String, lasts: Duration) {
        let until = Instant::now() + lasts.saturating_sub(EARLY).max(Duration::from_secs(1));
        *self.0.lock().expect("token lock") = Some((token, until));
    }
}

/// Whether `answer` is a token endpoint's refusal of the credentials (RFC 6749 §5.2), whatever
/// its status: an adapter says it as refused.
pub fn refused(answer: &Answer) -> bool {
    matches!(
        answer.json()["error"].as_str(),
        Some("invalid_client" | "invalid_grant" | "unauthorized_client")
    )
}

/// The words of a token endpoint's error (`error: error_description`), or none.
pub fn words(answer: &Answer) -> String {
    let json = answer.json();
    match (json["error"].as_str(), json["error_description"].as_str()) {
        (Some(error), Some(description)) => format!("{error}: {description}"),
        (Some(error), None) => error.to_string(),
        _ => String::new(),
    }
}

impl Vendor {
    /// A good token kept, or one asked for now. `Ok(Err(answer))`: the token endpoint did not
    /// give one, and `answer` is what it said, for the adapter; `Err`: it could not be asked.
    pub(super) async fn exchange(&self) -> Result<Result<(), Answer>, String> {
        let Some(Auth::Oauth2Token {
            token_base,
            token_path,
            grant,
        }) = &self.auth
        else {
            return Ok(Ok(()));
        };
        if self.token.now().is_some() {
            return Ok(Ok(()));
        }
        let path = self.filled(token_path)?;
        let origin = self.token_base.as_deref().unwrap_or(token_base);
        let url = target(origin, &path, &[]).map_err(|why| format!("{}: {why}", self.name))?;
        let form = match grant {
            Grant::ClientCredentials {
                client_id,
                client_secret,
                scope,
            } => form_urlencoded::Serializer::new(String::new())
                .append_pair("grant_type", "client_credentials")
                .append_pair("client_id", &self.filled(client_id)?)
                .append_pair("client_secret", &self.filled(client_secret)?)
                .append_pair("scope", scope)
                .finish(),
            Grant::JwtBearer { key, scope } => {
                // The audience is the entry's own token endpoint, even when a test answers it.
                let audience = format!("{token_base}{path}");
                let assertion = self.assertion(&self.filled(key)?, scope, &audience)?;
                form_urlencoded::Serializer::new(String::new())
                    .append_pair("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer")
                    .append_pair("assertion", &assertion)
                    .finish()
            }
        };
        let response = self
            .http
            .post(&url)
            .header(
                reqwest::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(form)
            .send()
            .await
            .map_err(|error| {
                self.scrub(&format!(
                    "{}'s token endpoint could not be reached: {}",
                    self.name,
                    error.without_url()
                ))
            })?;
        let status = response.status();
        let headers = response.headers().clone();
        let text = response.text().await.unwrap_or_default();
        let answer = Answer {
            status,
            text,
            headers,
        };
        let json = answer.json();
        let token = json["access_token"]
            .as_str()
            .filter(|token| !token.is_empty());
        match (status.is_success(), token) {
            (true, Some(token)) => {
                let lasts = json["expires_in"].as_u64().unwrap_or(300);
                self.token
                    .keep(token.to_string(), Duration::from_secs(lasts));
                Ok(Ok(()))
            }
            (true, None) => Ok(Err(Answer {
                status: StatusCode::BAD_GATEWAY,
                ..answer
            })),
            (false, _) => Ok(Err(answer)),
        }
    }

    /// A JWT bearer assertion (RFC 7523 §3) from a service account's key file: issuer its
    /// `client_email`, signed RS256 with its `private_key`, its `private_key_id` as `kid`.
    fn assertion(&self, key: &str, scope: &str, audience: &str) -> Result<String, String> {
        let unreadable = || {
            format!(
                "The {} account's key is not a service account's key file (JSON with client_email and private_key): connect it again.",
                self.name
            )
        };
        let file: Value = serde_json::from_str(key).map_err(|_| unreadable())?;
        let (Some(email), Some(private)) =
            (file["client_email"].as_str(), file["private_key"].as_str())
        else {
            return Err(unreadable());
        };
        let signer = jsonwebtoken::EncodingKey::from_rsa_pem(private.as_bytes())
            .map_err(|_| unreadable())?;
        let mut header = jsonwebtoken::Header::new(jsonwebtoken::Algorithm::RS256);
        header.kid = file["private_key_id"].as_str().map(str::to_string);
        let now = crate::machines::now_secs();
        let claims = serde_json::json!({
            "iss": email,
            "scope": scope,
            "aud": audience,
            "iat": now,
            "exp": now + ASSERTION,
        });
        jsonwebtoken::encode(&header, &claims, &signer).map_err(|_| unreadable())
    }
}
