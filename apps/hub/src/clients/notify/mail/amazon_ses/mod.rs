//! Amazon SES's API v2, each call signed with AWS Signature Version 4 for the service `ses` in the
//! account's region (`providers::vendor` computes the signature), as the catalog entry says. Read
//! from AWS's own pages on 2026-12-23
//! (https://docs.aws.amazon.com/ses/latest/APIReference-V2/API_SendEmail.html,
//! https://docs.aws.amazon.com/ses/latest/APIReference-V2/CommonErrors.html,
//! https://docs.aws.amazon.com/ses/latest/dg/troubleshoot-error-messages.html,
//! https://docs.aws.amazon.com/ses/latest/dg/manage-sending-quotas-errors.html):
//!
//! - `POST /v2/email/outbound-emails` takes `FromEmailAddress` (a verified identity; a friendly
//!   name allowed), `Destination.ToAddresses`, `ReplyToAddresses` and `Content.Simple`
//!   (`Subject`, `Body.Text`, `Body.Html`, each `{Data, Charset}`), and answers 200 `{MessageId}`;
//! - a refusal names its type (the `x-amzn-ErrorType` header, or `__type`, `code` or `Code` in
//!   the body) beside a `message`: 403 `UnrecognizedClientException`, `SignatureDoesNotMatch`,
//!   `IncompleteSignature`, `InvalidSignatureException` (the keys), `AccessDeniedException` (no
//!   `ses:SendEmail`); 400 `MessageRejected` ("Email address is not verified. The following
//!   identities failed the check …", the sender, or in the sandbox the recipient too),
//!   `MailFromDomainNotVerifiedException`, `SendingPausedException`, `AccountSuspendedException`,
//!   `BadRequestException`; 429 `TooManyRequestsException` and 400 `ThrottlingException` ("Maximum
//!   sending rate exceeded", tried again); 500 `InternalFailure`, 503 `ServiceUnavailable`.
//!
//! # Owns
//!
//! Nothing.
//!
//! # Serves
//!
//! [`open`], for `super::service`'s adapters.
//!
//! # Settings
//!
//! None: the keys and region are the caller's.
//!
//! # Depends on
//!
//! `crate::ops::providers::vendor` (the call and its signature), `super::model`.

use reqwest::Method;
use serde_json::{Value, json};

use super::model::{Adapter, Failure, Outgoing, Pending, Sent};
use super::service::{failure_of, next_for, not_sent, unreachable};
use crate::ops::providers::vendor::{Answer, Body, Vendor};

/// Its id in the email catalog.
pub const ID: &str = "amazon-ses";

const NEXT: &str = "Make an access key for an IAM user allowed ses:SendEmail (and ses:GetAccount for the check) in the IAM console, and connect it again in the Region it sends from.";
const IDENTITY: &str = "Send as an address of an identity verified in SES in this Region.";
const SANDBOX: &str = "In the SES sandbox every recipient must be verified too, until production access is granted (the SES console's Account dashboard).";

struct AmazonSes {
    api: Vendor,
}

/// AWS's error type: the header first, then the body's fields, without a namespace.
fn kind_of(answer: &Answer) -> String {
    let json = answer.json();
    let found = answer
        .header("x-amzn-errortype")
        .map(str::to_string)
        .or_else(|| {
            ["__type", "code", "Code"]
                .iter()
                .find_map(|field| json[*field].as_str().map(str::to_string))
        })
        .unwrap_or_default();
    let found = found.split(':').next().unwrap_or_default();
    found.rsplit('#').next().unwrap_or_default().to_string()
}

/// SES throttles with 429, or with a 400 `ThrottlingException`: both are tried again.
fn throttled(answer: &Answer) -> bool {
    answer.status.as_u16() == 429
        || (answer.status.as_u16() == 400 && kind_of(answer) == "ThrottlingException")
}

pub fn open(api: Vendor) -> Box<dyn Adapter> {
    Box::new(AmazonSes {
        api: api.throttled_when(throttled),
    })
}

/// The request SES's `SendEmail` takes for `message`.
pub fn body(message: &Outgoing) -> Value {
    let part = |data: &str| json!({ "Data": data, "Charset": "UTF-8" });
    let mut text = json!({ "Text": part(&message.text) });
    if let Some(html) = &message.html {
        text["Html"] = part(html);
    }
    let mut body = json!({
        "FromEmailAddress": message.from.header(),
        "Destination": { "ToAddresses": message.to },
        "Content": { "Simple": { "Subject": part(&message.subject), "Body": text } },
    });
    if let Some(reply) = &message.reply_to {
        body["ReplyToAddresses"] = json!([reply]);
    }
    body
}

impl Adapter for AmazonSes {
    fn send<'a>(&'a self, message: &'a Outgoing) -> Pending<'a, Sent> {
        Box::pin(async move {
            let answer = self
                .api
                .send(
                    Method::POST,
                    "/v2/email/outbound-emails",
                    &[],
                    Body::Json(body(message)),
                )
                .await
                .map_err(unreachable)?;
            let json = answer.json();
            if answer.status.is_success()
                && let Some(id) = json["MessageId"].as_str()
            {
                return Ok(Sent {
                    id: Some(id.to_string()),
                });
            }
            let kind = kind_of(&answer);
            let words = ["message", "Message"]
                .iter()
                .find_map(|field| json[*field].as_str())
                .unwrap_or_default();
            let failure = match kind.as_str() {
                "UnrecognizedClientException"
                | "SignatureDoesNotMatch"
                | "IncompleteSignature"
                | "InvalidSignatureException"
                | "ExpiredTokenException"
                | "AccessDeniedException"
                | "NotAuthorized" => Failure::AuthRefused,
                "MailFromDomainNotVerifiedException" => Failure::SenderRefused,
                "MessageRejected" if words.contains(&message.from.address) => {
                    Failure::SenderRefused
                }
                "MessageRejected" if message.to.iter().any(|to| words.contains(to)) => {
                    Failure::MailboxRefused
                }
                "MessageRejected" if words.to_ascii_lowercase().contains("not verified") => {
                    Failure::SenderRefused
                }
                "TooManyRequestsException" | "ThrottlingException" | "LimitExceededException" => {
                    Failure::RateLimited
                }
                _ => failure_of(&answer),
            };
            let said = format!("{kind} {words}");
            let next = if failure == Failure::MailboxRefused && kind == "MessageRejected" {
                SANDBOX
            } else {
                next_for(failure, NEXT, IDENTITY)
            };
            Err(not_sent(&self.api, &answer, failure, &said, next))
        })
    }

    fn describe(&self) -> String {
        format!("{}'s API", self.api.name())
    }
}
