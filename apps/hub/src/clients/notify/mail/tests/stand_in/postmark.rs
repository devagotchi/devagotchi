//! Postmark's Email API as its pages document it (read 2026-12-23,
//! https://postmarkapp.com/developer/api/email-api, https://postmarkapp.com/developer/api/overview,
//! https://postmarkapp.com/developer/api/server-api): `POST /email` with
//! `X-Postmark-Server-Token` and JSON (`From`, `To`, `Subject`, `TextBody`, `HtmlBody`,
//! `ReplyTo`, `MessageStream`), answered 200 `{To, SubmittedAt, MessageID, ErrorCode: 0, Message:
//! "OK"}`; refusals `{ErrorCode, Message}` with the code in `X-PM-ApiErrorCode`: 401 code 10, 422
//! code 300 for a From that is not a confirmed sender signature, 429, 500 code 101; `GET /server`
//! answers the server.

use serde_json::json;

use super::{Call, Gate, Kit, Shared, fields, json, router};
use crate::clients::notify::mail::model::Outgoing;

pub(crate) const KIT: Kit = Kit {
    id: "postmark",
    credentials: &[("server_token", "pm-server-token-for-the-tests")],
    key: "pm-server-token-for-the-tests",
    router: |books| router(books, answer),
    send_path: "/email",
    sent_id: "0a129aee-e1cd-480d-b08d-4f48548ff48d",
    request,
};

fn refusal(status: u16, code: i64, message: &str) -> axum::response::Response {
    json(
        status,
        json!({ "ErrorCode": code, "Message": message }),
        &[("x-pm-apierrorcode", code.to_string())],
    )
}

fn answer(books: &Shared, call: Call) -> axum::response::Response {
    let key = call.headers.get("x-postmark-server-token").cloned();
    let sends = call.method == "POST" && call.path == "/email";
    let from = sends.then(|| call.json()["From"].as_str().unwrap_or_default().to_string());
    let gate = books
        .lock()
        .unwrap()
        .gate(call.clone(), key.as_deref(), from.as_deref());
    match gate {
        Gate::Throttle => refusal(429, 0, "Rate limit exceeded: reduce your request rate."),
        Gate::Refuse => refusal(
            401,
            10,
            "Request does not contain a valid Server or Account token, or the wrong token type was used for the endpoint.",
        ),
        Gate::Fail => refusal(500, 101, "Internal server error."),
        Gate::Sender => refusal(
            422,
            300,
            &format!(
                "Invalid 'From' address: '{}' is not a verified sender signature.",
                from.unwrap_or_default()
            ),
        ),
        Gate::Pass if sends => json(
            200,
            json!({
                "To": call.json()["To"], "SubmittedAt": "2026-12-23T07:25:01.4178645-05:00",
                "MessageID": KIT.sent_id, "ErrorCode": 0, "Message": "OK"
            }),
            &[],
        ),
        Gate::Pass if call.method == "GET" && call.path == "/server" => json(
            200,
            json!({ "ID": 1, "Name": "Hub", "DeliveryType": "Live" }),
            &[],
        ),
        Gate::Pass => refusal(404, 0, "Not found."),
    }
}

fn request(call: &Call, message: &Outgoing) -> Vec<String> {
    let mut problems = fields(
        &call.json(),
        &[
            ("/From", json!(message.from.header())),
            ("/To", json!(message.to.join(","))),
            ("/Subject", json!(message.subject)),
            ("/TextBody", json!(message.text)),
            ("/HtmlBody", json!(message.html)),
            ("/ReplyTo", json!(message.reply_to)),
            ("/MessageStream", json!("outbound")),
        ],
    );
    if call.header("accept") != "application/json" {
        problems.push(format!("Accept: {}", call.header("accept")));
    }
    if call.header("x-postmark-server-token") != KIT.key {
        problems.push("the server token".into());
    }
    problems
}
