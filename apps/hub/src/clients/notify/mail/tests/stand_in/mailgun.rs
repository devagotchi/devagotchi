//! Mailgun's Messages API as its pages document it (read 2026-12-23,
//! https://documentation.mailgun.com/docs/mailgun/api-reference/send/mailgun/messages/post-v3--domain-name--messages,
//! https://documentation.mailgun.com/docs/mailgun/api-reference/api-overview): `POST
//! /v3/{domain}/messages` with HTTP Basic `api` and the key and `multipart/form-data` (`from`,
//! `to`, `subject`, `text`, `html`, `h:Reply-To`), answered 200 `{id, message: "Queued. Thank
//! you."}`; refusals `{message}`: 401 for the key, 400 for a field, 420 for the recipients limit of
//! `/messages`, 500. The US and EU regions answer alike; only their origins differ. The check is a
//! message in test mode, sent as a form.

use base64::{Engine, engine::general_purpose::STANDARD};
use serde_json::json;

use super::{Call, Gate, Kit, Shared, json, router};
use crate::clients::notify::mail::model::Outgoing;

const DOMAIN: &str = "mg.example.com";

pub(crate) const KIT: Kit = Kit {
    id: "mailgun",
    credentials: &[
        ("domain", DOMAIN),
        ("api_key", "mailgun-sending-key-for-the-tests"),
    ],
    key: "mailgun-sending-key-for-the-tests",
    router: |books| router(books, answer),
    send_path: "/v3/mg.example.com/messages",
    sent_id: "<20261223.1234@mg.example.com>",
    request,
};

pub(crate) const EU: Kit = Kit {
    id: "mailgun-eu",
    ..KIT
};

/// The form's fields, from a multipart body or a urlencoded one.
pub(crate) fn form(call: &Call) -> Vec<(String, String)> {
    let kind = call.header("content-type");
    if let Some(boundary) = kind.split("boundary=").nth(1) {
        return call
            .body
            .split(&format!("--{boundary}"))
            .filter_map(|part| {
                let name = part.split("name=\"").nth(1)?.split('"').next()?.to_string();
                let value = part
                    .split_once("\r\n\r\n")?
                    .1
                    .trim_end_matches("\r\n")
                    .to_string();
                Some((name, value))
            })
            .collect();
    }
    form_urlencoded::parse(call.body.as_bytes())
        .map(|(key, value)| (key.into_owned(), value.into_owned()))
        .collect()
}

fn value<'a>(fields: &'a [(String, String)], name: &str) -> Vec<&'a str> {
    fields
        .iter()
        .filter(|(each, _)| each == name)
        .map(|(_, value)| value.as_str())
        .collect()
}

fn answer(books: &Shared, call: Call) -> axum::response::Response {
    let key = call
        .header("authorization")
        .strip_prefix("Basic ")
        .and_then(|basic| STANDARD.decode(basic).ok())
        .map(|basic| String::from_utf8_lossy(&basic).into_owned())
        .and_then(|basic| basic.strip_prefix("api:").map(str::to_string));
    let sends = call.method == "POST" && call.path == format!("/v3/{DOMAIN}/messages");
    let fields = form(&call);
    let testmode = value(&fields, "o:testmode") == ["yes"];
    let from = (sends && !testmode).then(|| value(&fields, "from").join(","));
    let gate = books
        .lock()
        .unwrap()
        .gate(call.clone(), key.as_deref(), from.as_deref());
    match gate {
        Gate::Throttle => json(420, json!({ "message": "request limit exceeded" }), &[]),
        Gate::Refuse => json(401, json!({ "message": "Invalid private key" }), &[]),
        Gate::Fail => json(500, json!({ "message": "Internal server error" }), &[]),
        Gate::Sender => json(
            400,
            json!({ "message": "from parameter is not a valid address of this domain" }),
            &[],
        ),
        Gate::Pass if sends => json(
            200,
            json!({ "id": KIT.sent_id, "message": "Queued. Thank you." }),
            &[],
        ),
        Gate::Pass => json(404, json!({ "message": "Domain not found" }), &[]),
    }
}

fn request(call: &Call, message: &Outgoing) -> Vec<String> {
    let fields = form(call);
    let mut problems = Vec::new();
    if !call
        .header("content-type")
        .starts_with("multipart/form-data; boundary=")
    {
        problems.push(format!("content-type: {}", call.header("content-type")));
    }
    let header = message.from.header();
    let want: Vec<(&str, Vec<&str>)> = vec![
        ("from", vec![header.as_str()]),
        ("to", message.to.iter().map(String::as_str).collect()),
        ("subject", vec![message.subject.as_str()]),
        ("text", vec![message.text.as_str()]),
        ("html", message.html.iter().map(String::as_str).collect()),
        (
            "h:Reply-To",
            message.reply_to.iter().map(String::as_str).collect(),
        ),
    ];
    for (name, values) in want {
        if value(&fields, name) != values {
            problems.push(format!(
                "{name}: want {values:?}, got {:?}",
                value(&fields, name)
            ));
        }
    }
    if call.header("authorization")
        != format!("Basic {}", STANDARD.encode(format!("api:{}", KIT.key)))
    {
        problems.push("HTTP Basic api and the key".into());
    }
    problems
}
