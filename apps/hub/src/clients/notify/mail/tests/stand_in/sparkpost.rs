//! SparkPost's Transmissions API as its pages document it (read 2026-12-23,
//! https://developers.sparkpost.com/api/transmissions/, https://developers.sparkpost.com/api/):
//! `POST /api/v1/transmissions` (`/transmissions` under the stand-in's base, as under the entry's `/api/v1` one) with the bare key as `Authorization` and JSON (`recipients
//! [{address {email}}]`, `content {from {email, name}, subject, text, html, reply_to}`, `options`),
//! answered 200 `{results: {total_accepted_recipients, total_rejected_recipients, id}}`; refusals
//! `{errors: [{message, description, code}]}`: 401 for the key, 400 code 7001 for an unverified
//! sending domain (its status implied), 429, 500. `GET /api/v1/account` answers the account. The
//! US and EU regions answer alike.

use serde_json::json;

use super::{Call, Gate, Kit, Shared, fields, json, router};
use crate::clients::notify::mail::model::Outgoing;

pub(crate) const KIT: Kit = Kit {
    id: "sparkpost",
    credentials: &[("api_key", "sparkpost-key-for-the-tests")],
    key: "sparkpost-key-for-the-tests",
    router: |books| router(books, answer),
    send_path: "/transmissions",
    sent_id: "11668787484950529",
    request,
};

pub(crate) const EU: Kit = Kit {
    id: "sparkpost-eu",
    ..KIT
};

fn refusal(status: u16, message: &str, description: &str, code: &str) -> axum::response::Response {
    json(
        status,
        json!({ "errors": [{ "message": message, "description": description, "code": code }] }),
        &[],
    )
}

fn answer(books: &Shared, call: Call) -> axum::response::Response {
    let key = Some(call.header("authorization").to_string()).filter(|key| !key.is_empty());
    let sends = call.method == "POST" && call.path == "/transmissions";
    let from = sends.then(|| {
        call.json()["content"]["from"]["email"]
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
            "Too many requests",
            "Wait 1 to 5 seconds and try again.",
            "1101",
        ),
        Gate::Refuse => refusal(
            401,
            "Unauthorized.",
            "You don't have the needed authorization",
            "1100",
        ),
        Gate::Fail => refusal(500, "Internal server error", "", "1"),
        Gate::Sender => refusal(
            400,
            "Invalid domain",
            "Unconfigured or unverified sending domain.",
            "7001",
        ),
        Gate::Pass if sends => {
            let count = call.json()["recipients"].as_array().map_or(0, Vec::len);
            json(
                200,
                json!({ "results": { "total_rejected_recipients": 0,
                        "total_accepted_recipients": count, "id": KIT.sent_id } }),
                &[],
            )
        }
        Gate::Pass if call.path == "/account" => json(
            200,
            json!({ "results": { "customer_id": 123456, "status": "active" } }),
            &[],
        ),
        Gate::Pass => refusal(404, "resource not found", "", "1600"),
    }
}

fn request(call: &Call, message: &Outgoing) -> Vec<String> {
    let to: Vec<_> = message
        .to
        .iter()
        .map(|to| json!({ "address": { "email": to } }))
        .collect();
    let mut problems = fields(
        &call.json(),
        &[
            ("/recipients", json!(to)),
            ("/content/from/email", json!(message.from.address)),
            ("/content/from/name", json!(message.from.name)),
            ("/content/subject", json!(message.subject)),
            ("/content/text", json!(message.text)),
            ("/content/html", json!(message.html)),
            ("/content/reply_to", json!(message.reply_to)),
            ("/options/transactional", json!(true)),
        ],
    );
    if call.header("authorization") != KIT.key {
        problems.push("the key as the Authorization header".into());
    }
    problems
}
