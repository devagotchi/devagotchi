//! Amazon SES's API v2 as AWS documents it (read 2026-12-23,
//! https://docs.aws.amazon.com/ses/latest/APIReference-V2/API_SendEmail.html,
//! https://docs.aws.amazon.com/ses/latest/APIReference-V2/CommonErrors.html,
//! https://docs.aws.amazon.com/ses/latest/dg/troubleshoot-error-messages.html): every call signed
//! with Signature Version 4 (the access key read from its credential scope, which must be
//! `<region>/ses`); `POST /v2/email/outbound-emails` with JSON (`FromEmailAddress`,
//! `Destination.ToAddresses`, `Content.Simple`, `ReplyToAddresses`), answered 200 `{MessageId}`;
//! refusals named by `x-amzn-ErrorType` beside a `message`: 403 `UnrecognizedClientException`,
//! 400 `MessageRejected` "Email address is not verified. The following identities failed the
//! check in region …", 429 `TooManyRequestsException`, 500 `InternalFailure`; `GET
//! /v2/email/account` answers the account. AWS's pages do not show the error body's shape; this
//! stand-in answers as AWS's JSON protocols do (`message`, and the type in the header).

use serde_json::json;

use super::{Call, Gate, Kit, Shared, fields, json, router};
use crate::clients::notify::mail::model::Outgoing;

const REGION: &str = "eu-west-1";

pub(crate) const KIT: Kit = Kit {
    id: "amazon-ses",
    credentials: &[
        ("region", REGION),
        ("access_key_id", "AKIAFORTHEMAILTESTS1"),
        (
            "secret_access_key",
            "wJalrXUtnFEMI/K7MDENG+for-the-mail-tests",
        ),
    ],
    key: "AKIAFORTHEMAILTESTS1",
    router: |books| router(books, answer),
    send_path: "/v2/email/outbound-emails",
    sent_id: "010201a1b2c3d4e5-f6a7b8c9-ses-for-the-tests-000000",
    request,
};

/// The access key a request is signed with, when its signature is shaped as AWS's must be: in
/// this region, for SES.
fn access_key(call: &Call) -> Option<String> {
    let rest = call
        .header("authorization")
        .strip_prefix("AWS4-HMAC-SHA256 Credential=")?;
    let scope = rest.split(',').next()?;
    let parts: Vec<&str> = scope.split('/').collect();
    match parts.as_slice() {
        [key, _, region, "ses", "aws4_request"] if *region == REGION => Some(key.to_string()),
        _ => None,
    }
}

fn refusal(status: u16, kind: &str, message: &str) -> axum::response::Response {
    json(
        status,
        json!({ "message": message }),
        &[(
            "x-amzn-errortype",
            format!("{kind}:http://internal.amazon.com/coral/com.amazonaws.sesv2/"),
        )],
    )
}

fn answer(books: &Shared, call: Call) -> axum::response::Response {
    let key = access_key(&call);
    let sends = call.method == "POST" && call.path == "/v2/email/outbound-emails";
    let from = sends.then(|| {
        call.json()["FromEmailAddress"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    });
    let gate = books
        .lock()
        .unwrap()
        .gate(call.clone(), key.as_deref(), from.as_deref());
    match gate {
        Gate::Throttle => refusal(
            429,
            "TooManyRequestsException",
            "Maximum sending rate exceeded.",
        ),
        Gate::Refuse => refusal(
            403,
            "UnrecognizedClientException",
            "The security token included in the request is invalid.",
        ),
        Gate::Fail => refusal(
            500,
            "InternalFailure",
            "The request processing has failed because of an unknown error.",
        ),
        Gate::Sender => refusal(
            400,
            "MessageRejected",
            &format!(
                "Email address is not verified. The following identities failed the check in region {}: {}",
                REGION.to_ascii_uppercase(),
                from.unwrap_or_default()
            ),
        ),
        Gate::Pass if sends => json(200, json!({ "MessageId": KIT.sent_id }), &[]),
        Gate::Pass if call.method == "GET" && call.path == "/v2/email/account" => json(
            200,
            json!({ "ProductionAccessEnabled": false, "SendingEnabled": true,
                    "SendQuota": { "Max24HourSend": 200.0, "MaxSendRate": 1.0, "SentLast24Hours": 0.0 } }),
            &[],
        ),
        Gate::Pass => refusal(404, "NotFoundException", "Not found."),
    }
}

fn request(call: &Call, message: &Outgoing) -> Vec<String> {
    let part = |data: &str| json!({ "Data": data, "Charset": "UTF-8" });
    let mut problems = fields(
        &call.json(),
        &[
            ("/FromEmailAddress", json!(message.from.header())),
            ("/Destination/ToAddresses", json!(message.to)),
            ("/Content/Simple/Subject", part(&message.subject)),
            ("/Content/Simple/Body/Text", part(&message.text)),
            (
                "/Content/Simple/Body/Html",
                json!(message.html.as_deref().map(part)),
            ),
            (
                "/ReplyToAddresses",
                json!(message.reply_to.as_ref().map(|reply| [reply])),
            ),
        ],
    );
    let authorization = call.header("authorization");
    if access_key(call).as_deref() != Some(KIT.key)
        || !authorization.contains("SignedHeaders=content-type;host;x-amz-date, Signature=")
        || call.header("x-amz-date").len() != 16
    {
        problems.push(format!(
            "not signed as SigV4 for {REGION}/ses: {authorization}"
        ));
    }
    problems
}
