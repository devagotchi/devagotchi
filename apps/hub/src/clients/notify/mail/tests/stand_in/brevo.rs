//! Brevo's API v3 as its pages document it (read 2026-12-23,
//! https://developers.brevo.com/reference/sendtransacemail, https://developers.brevo.com/docs/how-it-works):
//! `POST /v3/smtp/email` (`/smtp/email` under the stand-in's base, as under the entry's `/v3` one) with the `api-key` header and JSON (`sender`, `to`, `subject`,
//! `textContent`, `htmlContent`, `replyTo`), answered 201 `{messageId}`; refusals `{code, message}`:
//! 401 `unauthorized`, 400 `invalid_parameter`, 429; `GET /v3/account` answers the account. What
//! an unverified sender is answered is not stated: this stand-in answers it 400
//! `invalid_parameter` with the sender named, as Brevo's field refusals are.

use serde_json::json;

use super::{Call, Gate, Kit, Shared, fields, json, router};
use crate::clients::notify::mail::model::Outgoing;

pub(crate) const KIT: Kit = Kit {
    id: "brevo",
    credentials: &[("api_key", "xkeysib-key-for-the-tests")],
    key: "xkeysib-key-for-the-tests",
    router: |books| router(books, answer),
    send_path: "/smtp/email",
    sent_id: "<202612230811.5787683@smtp-relay.mailin.fr>",
    request,
};

fn refusal(status: u16, code: &str, message: &str) -> axum::response::Response {
    json(status, json!({ "code": code, "message": message }), &[])
}

fn answer(books: &Shared, call: Call) -> axum::response::Response {
    let key = call.headers.get("api-key").cloned();
    let sends = call.method == "POST" && call.path == "/smtp/email";
    let from = sends.then(|| {
        call.json()["sender"]["email"]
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
            "too_many_requests",
            "The expected rate limit is exceeded.",
        ),
        Gate::Refuse => refusal(401, "unauthorized", "Key not found"),
        Gate::Fail => refusal(500, "internal_error", "Internal server error"),
        Gate::Sender => refusal(
            400,
            "invalid_parameter",
            "Sending has been rejected because the sender you used is not valid.",
        ),
        Gate::Pass if sends => json(201, json!({ "messageId": KIT.sent_id }), &[]),
        Gate::Pass if call.path == "/account" => json(
            200,
            json!({ "email": "owner@example.com", "plan": [{ "type": "free" }] }),
            &[],
        ),
        Gate::Pass => refusal(404, "document_not_found", "Not found"),
    }
}

fn request(call: &Call, message: &Outgoing) -> Vec<String> {
    let to: Vec<_> = message.to.iter().map(|to| json!({ "email": to })).collect();
    let mut problems = fields(
        &call.json(),
        &[
            ("/sender/email", json!(message.from.address)),
            ("/sender/name", json!(message.from.name)),
            ("/to", json!(to)),
            ("/subject", json!(message.subject)),
            ("/textContent", json!(message.text)),
            ("/htmlContent", json!(message.html)),
            ("/replyTo/email", json!(message.reply_to)),
        ],
    );
    if call.header("api-key") != KIT.key {
        problems.push("the api-key header".into());
    }
    problems
}
