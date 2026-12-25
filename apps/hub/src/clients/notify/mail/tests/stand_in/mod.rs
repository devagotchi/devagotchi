//! Stand-ins: a mail server (`smtp`) and every API vendor the hub has a mail adapter for, each
//! answering as its vendor's own documentation says (the pages and the date read at the top of its
//! file, as in `.ai/ops/research/2026-12-23-mail-providers.md`). A vendor's stand-in is a router
//! over [`Books`]: every call kept, the one key it takes, the one sender it knows ([`VERIFIED`]),
//! and the trouble a test asks for (throttling, a failure of its own). The conformance suite
//! (`super::conformance`) runs every adapter against its own; `super::requests` reads what each
//! adapter sent against what its vendor documents.

pub(crate) mod amazon_ses;
pub(crate) mod brevo;
pub(crate) mod mailgun;
pub(crate) mod mailjet;
pub(crate) mod postmark;
pub(crate) mod resend;
pub(crate) mod sendgrid;
pub(crate) mod smtp;
pub(crate) mod sparkpost;

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use axum::{
    Router,
    body::Bytes,
    extract::State,
    http::{HeaderMap, Method, Uri},
    response::Response,
};

/// The one sender every stand-in knows: a verified address of a verified domain.
pub(crate) const VERIFIED: &str = "hub@example.com";

/// One call as the stand-in received it.
#[derive(Debug, Clone, Default)]
pub(crate) struct Call {
    pub(crate) method: String,
    pub(crate) path: String,
    /// Each header, its name lowercase.
    pub(crate) headers: BTreeMap<String, String>,
    pub(crate) body: String,
}

impl Call {
    pub(crate) fn header(&self, name: &str) -> &str {
        self.headers
            .get(name)
            .map(String::as_str)
            .unwrap_or_default()
    }

    pub(crate) fn json(&self) -> serde_json::Value {
        serde_json::from_str(&self.body).unwrap_or_default()
    }
}

/// What a call is let through as.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Gate {
    Pass,
    /// The vendor is limiting the caller: answer as it does.
    Throttle,
    /// Not the key it takes.
    Refuse,
    /// A sender it does not know.
    Sender,
    /// A failure of its own (5xx).
    Fail,
}

#[derive(Default)]
pub(crate) struct Books {
    /// The one key it takes.
    pub(crate) key: String,
    pub(crate) calls: Vec<Call>,
    throttle: u32,
    failing: bool,
}

pub(crate) type Shared = Arc<Mutex<Books>>;

impl Books {
    /// The call kept; how to answer it, given the key and sender it carries (no sender: a call
    /// that sends nothing).
    pub(crate) fn gate(&mut self, call: Call, key: Option<&str>, from: Option<&str>) -> Gate {
        self.calls.push(call);
        if self.throttle > 0 {
            self.throttle -= 1;
            return Gate::Throttle;
        }
        if key != Some(self.key.as_str()) {
            return Gate::Refuse;
        }
        if self.failing {
            return Gate::Fail;
        }
        match from {
            Some(from) if !from.contains(VERIFIED) => Gate::Sender,
            _ => Gate::Pass,
        }
    }
}

/// One vendor's stand-in: how its API is reached, and what an adapter must send it.
pub(crate) struct Kit {
    /// Its entry's id in the email catalog.
    pub(crate) id: &'static str,
    /// The credentials as the operator connects them, by the entry's credential ids.
    pub(crate) credentials: &'static [(&'static str, &'static str)],
    /// The one of them the stand-in checks.
    pub(crate) key: &'static str,
    pub(crate) router: fn(Shared) -> Router,
    /// The path a message is sent to, and the id the stand-in gives it.
    pub(crate) send_path: &'static str,
    pub(crate) sent_id: &'static str,
    /// What is wrong with a send's request, against the vendor's documentation, for `message`.
    pub(crate) request: fn(&Call, &crate::clients::notify::mail::model::Outgoing) -> Vec<String>,
}

impl Kit {
    pub(crate) fn credentials(&self) -> BTreeMap<String, String> {
        self.credentials
            .iter()
            .map(|(id, value)| (id.to_string(), value.to_string()))
            .collect()
    }

    /// The same credentials with the checked one replaced by a key the stand-in refuses.
    pub(crate) fn refused(&self) -> BTreeMap<String, String> {
        self.credentials
            .iter()
            .map(|(id, value)| {
                let value = if *value == self.key {
                    "refused-key-0000".to_string()
                } else {
                    value.to_string()
                };
                (id.to_string(), value)
            })
            .collect()
    }
}

/// Every vendor's stand-in, one per API entry of the email catalog.
pub(crate) const VENDORS: [&Kit; 10] = [
    &amazon_ses::KIT,
    &brevo::KIT,
    &mailgun::KIT,
    &mailgun::EU,
    &mailjet::KIT,
    &postmark::KIT,
    &resend::KIT,
    &sendgrid::KIT,
    &sparkpost::KIT,
    &sparkpost::EU,
];

/// A running stand-in.
pub(crate) struct StandIn {
    pub(crate) url: String,
    pub(crate) books: Shared,
}

impl StandIn {
    pub(crate) async fn start(kit: &Kit) -> StandIn {
        let books: Shared = Arc::new(Mutex::new(Books {
            key: kit.key.to_string(),
            ..Books::default()
        }));
        let app = (kit.router)(books.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        StandIn { url, books }
    }

    /// Answer the next `n` calls as the vendor does when it is limiting the caller.
    pub(crate) fn throttle(&self, n: u32) {
        self.books.lock().unwrap().throttle = n;
    }

    /// Answer every call as the vendor does when it fails on its side.
    pub(crate) fn fail(&self) {
        self.books.lock().unwrap().failing = true;
    }

    pub(crate) fn calls(&self) -> Vec<Call> {
        self.books.lock().unwrap().calls.clone()
    }
}

/// A call as a vendor's handler takes it, for its books.
pub(crate) fn call_of(method: &Method, uri: &Uri, headers: &HeaderMap, body: &Bytes) -> Call {
    Call {
        method: method.to_string(),
        path: uri.path().to_string(),
        headers: headers
            .iter()
            .map(|(name, value)| {
                (
                    name.as_str().to_ascii_lowercase(),
                    value.to_str().unwrap_or_default().to_string(),
                )
            })
            .collect(),
        body: String::from_utf8_lossy(body).into_owned(),
    }
}

/// A JSON answer with its status (and headers).
pub(crate) fn json(
    status: u16,
    body: serde_json::Value,
    headers: &[(&'static str, String)],
) -> Response {
    let mut response = Response::builder()
        .status(status)
        .header("content-type", "application/json");
    for (name, value) in headers {
        response = response.header(*name, value);
    }
    response.body(body.to_string().into()).unwrap()
}

/// The handler every vendor's router mounts, over its own `answer`.
pub(crate) type Handler = fn(&Shared, Call) -> Response;

/// A router that sends every call to `handler`.
pub(crate) fn router(books: Shared, handler: Handler) -> Router {
    Router::new()
        .fallback(
            move |State(books): State<Shared>,
                  method: Method,
                  uri: Uri,
                  headers: HeaderMap,
                  body: Bytes| async move {
                handler(&books, call_of(&method, &uri, &headers, &body))
            },
        )
        .with_state(books)
}

/// Each of `want`'s fields that `got` (a JSON body) does not hold as it should; a `null` wanted is
/// a field left out.
pub(crate) fn fields(got: &serde_json::Value, want: &[(&str, serde_json::Value)]) -> Vec<String> {
    want.iter()
        .filter(|(pointer, value)| match got.pointer(pointer) {
            None => !value.is_null(),
            Some(found) => found != value,
        })
        .map(|(pointer, value)| format!("{pointer}: want {value}, got {:?}", got.pointer(pointer)))
        .collect()
}
