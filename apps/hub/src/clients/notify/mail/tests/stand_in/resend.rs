//! Resend's API as its pages document it (read 2026-12-23,
//! https://resend.com/docs/api-reference/emails/send-email, https://resend.com/docs/api-reference/errors,
//! https://resend.com/docs/api-reference/rate-limit): `POST /emails` with a bearer key and JSON
//! (`from`, `to`, `subject`, `text`, `html`, `reply_to`), answered 200 `{id}`; refusals
//! `{statusCode, name, message}`: 401 `validation_error` "API key is invalid" on a sending
//! endpoint, 403 `validation_error` for an unverified domain, 429 `rate_limit_exceeded` with
//! `retry-after`, 500 `application_error`. A key with Sending access answers every read 401
//! `restricted_api_key`; a request without a `User-Agent` is refused 403.

use serde_json::json;

use super::{Call, Gate, Kit, Shared, fields, json, router};
use crate::clients::notify::mail::model::Outgoing;

pub(crate) const KIT: Kit = Kit {
    id: "resend",
    credentials: &[("api_key", "re_sending_key_for_the_tests")],
    key: "re_sending_key_for_the_tests",
    router: |books| router(books, answer),
    send_path: "/emails",
    sent_id: "49a3999c-0ce1-4ea6-ab68-afcd6dc2e794",
    request,
};

fn refusal(status: u16, name: &str, message: &str) -> axum::response::Response {
    let retry = if status == 429 {
        vec![("retry-after", "1".to_string())]
    } else {
        Vec::new()
    };
    json(
        status,
        json!({ "statusCode": status, "name": name, "message": message }),
        &retry,
    )
}

fn answer(books: &Shared, call: Call) -> axum::response::Response {
    if call.header("user-agent").is_empty() {
        return refusal(
            403,
            "validation_error",
            "Requests without a User-Agent are rejected.",
        );
    }
    let key = call
        .header("authorization")
        .strip_prefix("Bearer ")
        .map(str::to_string);
    let sends = call.method == "POST" && call.path == "/emails";
    let from = sends.then(|| call.json()["from"].as_str().unwrap_or_default().to_string());
    let gate = books
        .lock()
        .unwrap()
        .gate(call.clone(), key.as_deref(), from.as_deref());
    match gate {
        Gate::Throttle => refusal(
            429,
            "rate_limit_exceeded",
            "Too many requests. You can only make 10 requests per second.",
        ),
        Gate::Refuse => refusal(401, "validation_error", "API key is invalid"),
        Gate::Fail => refusal(500, "application_error", "An unexpected error occurred."),
        Gate::Sender => refusal(
            403,
            "validation_error",
            "The example.org domain is not verified. Please, add and verify your domain on https://resend.com/domains",
        ),
        Gate::Pass if sends => json(200, json!({ "id": KIT.sent_id }), &[]),
        // The key has Sending access only: every read is restricted, which proves the key.
        Gate::Pass => refusal(
            401,
            "restricted_api_key",
            "This API key is restricted to only send emails.",
        ),
    }
}

fn request(call: &Call, message: &Outgoing) -> Vec<String> {
    let mut problems = fields(
        &call.json(),
        &[
            ("/from", json!(message.from.header())),
            ("/to", json!(message.to)),
            ("/subject", json!(message.subject)),
            ("/text", json!(message.text)),
            ("/html", json!(message.html)),
            ("/reply_to", json!(message.reply_to)),
        ],
    );
    if call.header("authorization") != format!("Bearer {}", KIT.key) {
        problems.push("the bearer key".into());
    }
    problems
}
