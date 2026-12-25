//! Mailjet's Send API v3.1 as its pages document it (read 2026-12-23,
//! https://dev.mailjet.com/docs/email-api/send-api-v31/send-basic-email.md,
//! https://dev.mailjet.com/docs/email-api/send-api-v31/send-api-errors.md): `POST /v3.1/send`
//! with HTTP Basic (API key, secret key) and JSON (`Messages [{From, To, ReplyTo, Subject,
//! TextPart, HTMLPart}]`), answered 200 with each message's `Status` and its recipients'
//! `MessageID`; a refusal for the call is one `{ErrorIdentifier, ErrorCode, StatusCode,
//! ErrorMessage}` (401 `mj-0015`), for a message its `Errors` (403 `send-0008` for a From that is
//! not authorized); 429; 500. `GET /v3/REST/sender` lists the senders.

use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::json;

use super::{Call, Gate, Kit, Shared, fields, json, router};
use crate::clients::notify::mail::model::Outgoing;

pub(crate) const KIT: Kit = Kit {
    id: "mailjet",
    credentials: &[
        ("api_key", "mailjet-public-key-for-the-tests"),
        ("secret_key", "mailjet-secret-key-for-the-tests"),
    ],
    key: "mailjet-secret-key-for-the-tests",
    router: |books| router(books, answer),
    send_path: "/v3.1/send",
    sent_id: "1152921510000000001",
    request,
};

fn one(status: u16, code: &str, message: &str) -> axum::response::Response {
    json(
        status,
        json!({ "ErrorIdentifier": "06df1144-c6f3-4ca7-8885-7ec5d4344113", "ErrorCode": code,
                "StatusCode": status, "ErrorMessage": message }),
        &[],
    )
}

fn answer(books: &Shared, call: Call) -> axum::response::Response {
    let basic = call
        .header("authorization")
        .strip_prefix("Basic ")
        .and_then(|basic| STANDARD.decode(basic).ok())
        .map(|basic| String::from_utf8_lossy(&basic).into_owned())
        .unwrap_or_default();
    let key = basic
        .strip_prefix("mailjet-public-key-for-the-tests:")
        .map(str::to_string);
    let sends = call.method == "POST" && call.path == "/v3.1/send";
    let from = sends.then(|| {
        call.json()["Messages"][0]["From"]["Email"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    });
    let gate = books
        .lock()
        .unwrap()
        .gate(call.clone(), key.as_deref(), from.as_deref());
    match gate {
        Gate::Throttle => one(429, "mj-0006", "Too many requests"),
        Gate::Refuse => one(
            401,
            "mj-0015",
            "API key authentication/authorization failure. You may be unauthorized to access the API or your API key may be expired. Visit API keys management section to check your keys.",
        ),
        Gate::Fail => one(500, "", "Internal Server Error"),
        Gate::Sender => json(
            400,
            json!({ "Messages": [{ "Status": "error", "Errors": [{
                "ErrorIdentifier": "f987008f-251a-4dff-8ffc-40f1583ad7bc", "ErrorCode": "send-0008",
                "StatusCode": 403, "ErrorMessage": format!("\"{}\" is not an authorized sender email address for your account.", from.unwrap_or_default()),
                "ErrorRelatedTo": ["From"] }] }] }),
            &[],
        ),
        Gate::Pass if sends => json(
            200,
            json!({ "Messages": [{ "Status": "success", "To": [{
                "Email": call.json()["Messages"][0]["To"][0]["Email"], "MessageUUID": "123",
                "MessageID": 1152921510000000001u64,
                "MessageHref": "https://api.mailjet.com/v3/message/1152921510000000001" }] }] }),
            &[],
        ),
        Gate::Pass if call.path == "/v3/REST/sender" => json(
            200,
            json!({ "Count": 1, "Data": [{ "Email": super::VERIFIED, "Status": "Active" }], "Total": 1 }),
            &[],
        ),
        Gate::Pass => one(404, "mj-0002", "Not found"),
    }
}

fn request(call: &Call, message: &Outgoing) -> Vec<String> {
    let to: Vec<_> = message.to.iter().map(|to| json!({ "Email": to })).collect();
    let mut problems = fields(
        &call.json(),
        &[
            ("/Messages/0/From/Email", json!(message.from.address)),
            ("/Messages/0/From/Name", json!(message.from.name)),
            ("/Messages/0/To", json!(to)),
            ("/Messages/0/Subject", json!(message.subject)),
            ("/Messages/0/TextPart", json!(message.text)),
            ("/Messages/0/HTMLPart", json!(message.html)),
            ("/Messages/0/ReplyTo/Email", json!(message.reply_to)),
        ],
    );
    let want = format!(
        "Basic {}",
        STANDARD.encode("mailjet-public-key-for-the-tests:mailjet-secret-key-for-the-tests")
    );
    if call.header("authorization") != want {
        problems.push("HTTP Basic with the key pair".into());
    }
    problems
}
