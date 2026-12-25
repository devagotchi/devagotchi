//! SparkPost's Transmissions API (now Bird Email), in the US or the EU region (its own entries,
//! `sparkpost` and `sparkpost-eu`), with the key as the bare `Authorization` header as the catalog
//! entry says. Read from SparkPost's own pages on 2026-12-23
//! (https://developers.sparkpost.com/api/transmissions/, https://developers.sparkpost.com/api/):
//!
//! - `POST /transmissions` (under the base's `/api/v1`) takes `recipients [{address {email}}]`,
//!   `content {from {email, name}, subject, text, html, reply_to}` and `options {transactional}`,
//!   and answers 200 `{results: {total_accepted_recipients, total_rejected_recipients, id}}`;
//! - a refusal is `{errors: [{message, description, code}]}`: 401 (the key), 403 (a key without
//!   the Transmissions permission), code 7001 (an unconfigured or unverified sending domain),
//!   1400 (a field missing), 420 (a daily, monthly or sandbox sending limit) and 429, 500, 503.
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
//! None: the key is the caller's.
//!
//! # Depends on
//!
//! `crate::ops::providers::vendor` (the call), `super::model`.

use reqwest::Method;
use serde_json::{Value, json};

use super::model::{Adapter, Failure, Outgoing, Pending, Sent};
use super::service::{failure_of, next_for, not_sent, unreachable};
use crate::ops::providers::vendor::{Body, Vendor};

/// Its id in the email catalog: the US region.
pub const ID: &str = "sparkpost";
/// The EU region's entry.
pub const EU: &str = "sparkpost-eu";

const NEXT: &str = "Make an API key with the Transmissions: Read/Write permission (Configuration › API Keys) in the region the account is in, and connect it again.";
const DOMAIN: &str =
    "Send as an address of a sending domain verified in SparkPost (Configuration › Domains).";

struct SparkPost {
    api: Vendor,
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(SparkPost { api })
}

/// The request SparkPost's `POST /api/v1/transmissions` takes for `message`.
pub fn body(message: &Outgoing) -> Value {
    let mut from = json!({ "email": message.from.address });
    if let Some(name) = &message.from.name {
        from["name"] = json!(name);
    }
    let mut content = json!({
        "from": from,
        "subject": message.subject,
        "text": message.text,
    });
    if let Some(html) = &message.html {
        content["html"] = json!(html);
    }
    if let Some(reply) = &message.reply_to {
        content["reply_to"] = json!(reply);
    }
    json!({
        "options": { "transactional": true },
        "recipients": message.to.iter().map(|to| json!({ "address": { "email": to } })).collect::<Vec<_>>(),
        "content": content,
    })
}

impl Adapter for SparkPost {
    fn send<'a>(&'a self, message: &'a Outgoing) -> Pending<'a, Sent> {
        Box::pin(async move {
            let answer = self
                .api
                .send(
                    Method::POST,
                    "/transmissions",
                    &[],
                    Body::Json(body(message)),
                )
                .await
                .map_err(unreachable)?;
            let json = answer.json();
            let results = &json["results"];
            let accepted = results["total_accepted_recipients"].as_u64();
            if answer.status.is_success() && accepted == Some(message.to.len() as u64) {
                return Ok(Sent {
                    id: results["id"].as_str().map(str::to_string),
                });
            }
            if answer.status.is_success() {
                return Err(not_sent(
                    &self.api,
                    &answer,
                    Failure::MailboxRefused,
                    "it did not accept every recipient",
                    "",
                ));
            }
            let error = &json["errors"][0];
            let code = error["code"].as_str().unwrap_or_default();
            let words = [error["message"].as_str(), error["description"].as_str()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(": ");
            let failure = match code {
                "7001" => Failure::SenderRefused,
                "1400" | "1300" if words.to_ascii_lowercase().contains("recipient") => {
                    Failure::MailboxRefused
                }
                _ => failure_of(&answer),
            };
            Err(not_sent(
                &self.api,
                &answer,
                failure,
                &format!("{code} {words}"),
                next_for(failure, NEXT, DOMAIN),
            ))
        })
    }

    fn describe(&self) -> String {
        format!("{}'s Transmissions API", self.api.name())
    }
}
