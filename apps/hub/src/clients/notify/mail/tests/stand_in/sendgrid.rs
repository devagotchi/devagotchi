//! Twilio SendGrid's v3 Mail Send as its pages document it (read 2026-12-23,
//! https://www.twilio.com/docs/sendgrid/api-reference/mail-send/mail-send,
//! https://www.twilio.com/docs/sendgrid/api-reference/how-to-use-the-sendgrid-v3-api/responses,
//! https://www.twilio.com/docs/api/errors/60222): `POST /v3/mail/send` with a bearer key and JSON
//! (`personalizations[].to[]`, `from`, `reply_to`, `subject`, `content[]`, text/plain first),
//! answered 202 with no body and the id in `X-Message-ID`; refusals `{errors: [{message, field}]}`:
//! 401 "authorization required", 403 "The from address does not match a verified Sender
//! Identity", 429 "too many requests", 500 "internal server error"; `GET /v3/scopes` answers the
//! key's scopes.

use serde_json::json;

use super::{Call, Gate, Kit, Shared, fields, json, router};
use crate::clients::notify::mail::model::Outgoing;

pub(crate) const KIT: Kit = Kit {
    id: "sendgrid",
    credentials: &[("api_key", "SG.key-for-the-tests.mail-send")],
    key: "SG.key-for-the-tests.mail-send",
    router: |books| router(books, answer),
    send_path: "/v3/mail/send",
    sent_id: "W1aZ8Vc3Rku3m3iQbGnKvg",
    request,
};

fn refusal(status: u16, message: &str, field: Option<&str>) -> axum::response::Response {
    json(
        status,
        json!({ "errors": [{ "message": message, "field": field, "help": null }] }),
        &[],
    )
}

fn answer(books: &Shared, call: Call) -> axum::response::Response {
    let key = call
        .header("authorization")
        .strip_prefix("Bearer ")
        .map(str::to_string);
    let sends = call.method == "POST" && call.path == "/v3/mail/send";
    let from = sends.then(|| {
        call.json()["from"]["email"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    });
    let gate = books
        .lock()
        .unwrap()
        .gate(call.clone(), key.as_deref(), from.as_deref());
    match gate {
        Gate::Throttle => refusal(429, "too many requests", None),
        Gate::Refuse => refusal(401, "authorization required", None),
        Gate::Fail => refusal(500, "internal server error", None),
        Gate::Sender => refusal(
            403,
            "The from address does not match a verified Sender Identity. Mail cannot be sent until this error is resolved.",
            Some("from"),
        ),
        Gate::Pass if sends => axum::response::Response::builder()
            .status(202)
            .header("x-message-id", KIT.sent_id)
            .body(axum::body::Body::empty())
            .unwrap(),
        Gate::Pass if call.path == "/v3/scopes" => {
            json(200, json!({ "scopes": ["mail.send"] }), &[])
        }
        Gate::Pass => refusal(404, "not found", None),
    }
}

fn request(call: &Call, message: &Outgoing) -> Vec<String> {
    let to: Vec<_> = message.to.iter().map(|to| json!({ "email": to })).collect();
    let mut problems = fields(
        &call.json(),
        &[
            ("/personalizations/0/to", json!(to)),
            ("/from/email", json!(message.from.address)),
            ("/from/name", json!(message.from.name)),
            ("/subject", json!(message.subject)),
            (
                "/content/0",
                json!({ "type": "text/plain", "value": message.text }),
            ),
            (
                "/content/1",
                json!(
                    message
                        .html
                        .as_ref()
                        .map(|html| json!({ "type": "text/html", "value": html }))
                ),
            ),
            ("/reply_to/email", json!(message.reply_to)),
        ],
    );
    if call.header("authorization") != format!("Bearer {}", KIT.key) {
        problems.push("the bearer key".into());
    }
    problems
}
