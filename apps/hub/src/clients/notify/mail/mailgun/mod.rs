//! Mailgun's Messages API, in the US or the EU region (its own entries, `mailgun` and
//! `mailgun-eu`, each with its region's origin), with HTTP Basic (`api` and the key) as the
//! catalog entry says. Read from Mailgun's own pages on 2026-12-23
//! (https://documentation.mailgun.com/docs/mailgun/api-reference/send/mailgun/messages/post-v3--domain-name--messages,
//! https://documentation.mailgun.com/docs/mailgun/api-reference/api-overview,
//! https://documentation.mailgun.com/docs/mailgun/api-reference/authentication):
//!
//! - `POST /v3/{domain}/messages` takes `multipart/form-data`: `from` (`Name <address>`), `to`,
//!   `subject`, `text`, `html`, and a header as `h:<Header>` (`h:Reply-To`); it answers 200
//!   `{id, message: "Queued. Thank you."}`;
//! - a refusal is `{message}`: 401 (the key), 403 (a key that may not do this: a domain's sending
//!   key used for another domain), 400 (a field), 404 (no such domain in this region), 420 for
//!   the recipients limit of `/messages` and 429 for every other limit, 500;
//! - a domain's region is fixed, and the API's host must be its region's.
//!
//! The domain is the account's `domain` credential, checked as one path segment before it is
//! used. A domain's sending key may only send: its proof is the entry's check, a send in test
//! mode (`o:testmode=yes`, processed and not delivered).
//!
//! # Owns
//!
//! Nothing.
//!
//! # Serves
//!
//! [`open`], for `super::service`'s adapters, both regions.
//!
//! # Settings
//!
//! None: the domain and key are the caller's.
//!
//! # Depends on
//!
//! `crate::ops::providers::vendor` (the call), `super::model`.

use reqwest::Method;

use super::model::{Adapter, Failure, MailError, Outgoing, Pending, Sent};
use super::service::{failure_of, next_for, not_sent, unreachable};
use crate::ops::providers::vendor::{Answer, Body, Vendor};

/// Its id in the email catalog: the US region.
pub const ID: &str = "mailgun";
/// The EU region's entry.
pub const EU: &str = "mailgun-eu";

const NEXT: &str = "Make a sending key for the domain (Send › Domains › the domain › Sending keys) at app.mailgun.com, in the region the domain was made in, and connect it again.";
const DOMAIN: &str =
    "Send as an address of the sending domain this key is for, verified in Mailgun.";
/// The boundary between the form's parts; a value that holds it is refused.
const BOUNDARY: &str = "hub-mail-form-5d0c9e2a41b7";

struct Mailgun {
    api: Vendor,
}

/// Mailgun throttles `/messages`'s recipients with 420, the rest with 429: both are tried again.
fn throttled(answer: &Answer) -> bool {
    matches!(answer.status.as_u16(), 420 | 429)
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(Mailgun {
        api: api.throttled_when(throttled),
    })
}

/// The form fields Mailgun's `POST /v3/{domain}/messages` takes for `message`.
pub fn fields(message: &Outgoing) -> Vec<(&'static str, String)> {
    let mut fields = vec![("from", message.from.header())];
    fields.extend(message.to.iter().map(|to| ("to", to.clone())));
    fields.extend([
        ("subject", message.subject.clone()),
        ("text", message.text.clone()),
    ]);
    if let Some(html) = &message.html {
        fields.push(("html", html.clone()));
    }
    if let Some(reply) = &message.reply_to {
        fields.push(("h:Reply-To", reply.clone()));
    }
    fields
}

/// `fields` as `multipart/form-data` (RFC 7578), each a text part.
pub fn form(fields: &[(&'static str, String)]) -> Result<String, MailError> {
    let mut out = String::new();
    for (name, value) in fields {
        if value.contains(BOUNDARY) {
            return Err(MailError::new(
                Failure::Invalid,
                "The message holds the form's own boundary; it was not sent.",
            ));
        }
        out.push_str(&format!(
            "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"{name}\"\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{value}\r\n"
        ));
    }
    out.push_str(&format!("--{BOUNDARY}--\r\n"));
    Ok(out)
}

impl Adapter for Mailgun {
    fn send<'a>(&'a self, message: &'a Outgoing) -> Pending<'a, Sent> {
        Box::pin(async move {
            let domain = self
                .api
                .filled("{domain}")
                .map_err(|why| MailError::new(Failure::AuthRefused, why))?;
            let fine = !domain.is_empty()
                && domain.len() <= 253
                && !domain.starts_with('.')
                && !domain.contains("..")
                && domain
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'.' || byte == b'-');
            if !fine {
                return Err(MailError::new(
                    Failure::Invalid,
                    format!(
                        "{domain:?} is not a domain name: connect Mailgun again with the sending domain."
                    ),
                ));
            }
            let text = form(&fields(message))?;
            let answer = self
                .api
                .send(
                    Method::POST,
                    &format!("/v3/{domain}/messages"),
                    &[],
                    Body::Text {
                        kind: "multipart/form-data; boundary=hub-mail-form-5d0c9e2a41b7",
                        text,
                    },
                )
                .await
                .map_err(unreachable)?;
            let json = answer.json();
            if answer.status.is_success()
                && let Some(id) = json["id"].as_str()
            {
                return Ok(Sent {
                    id: Some(id.to_string()),
                });
            }
            let said = json["message"]
                .as_str()
                .map(str::to_string)
                .unwrap_or_else(|| answer.text.chars().take(200).collect());
            let lower = said.to_ascii_lowercase();
            let status = answer.status.as_u16();
            let failure = match status {
                404 => Failure::SenderRefused,
                400 if lower.contains("from") || lower.contains("sender") => Failure::SenderRefused,
                400 if lower.contains("to") || lower.contains("recipient") => {
                    Failure::MailboxRefused
                }
                _ => failure_of(&answer),
            };
            Err(not_sent(
                &self.api,
                &answer,
                failure,
                &said,
                next_for(failure, NEXT, DOMAIN),
            ))
        })
    }

    fn describe(&self) -> String {
        format!("{}'s Messages API", self.api.name())
    }
}
