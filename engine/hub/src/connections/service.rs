//! The one owner of a connection's calls (G1): checking a key against its service, calling a
//! service through a tenant's connection with the key attached and taken out of the answer,
//! and the list an agent sees. Every surface (MCP, the page) calls these.

use std::{sync::Arc, time::Duration};

use devagotchi_contracts::BridgeError;
use serde_json::Value;

use super::catalog::{self, Service};
use super::model::{
    ADD_PATH, CallAnswer, CallIn, ConnectionView, ConnectionsView, EmailSendIn, EmailSent,
    MAX_RECIPIENTS,
};
use crate::{identity::Sealer, identity::accounts::Accounts};

/// The longest answer a call returns; more is cut, and says so.
const MAX_ANSWER: usize = 256 * 1024;
/// The largest body a call may send.
const MAX_BODY: usize = 1024 * 1024;

/// A tenant's connections and the calls through them.
pub struct Connections {
    accounts: Arc<Accounts>,
    sealer: Sealer,
    http: reqwest::Client,
    /// Tests send every service's calls to a stand-in here.
    base_override: std::sync::RwLock<Option<String>>,
}

pub(crate) fn refuse(code: &str, message: impl Into<String>) -> BridgeError {
    BridgeError::new(code, message)
}

impl Connections {
    pub fn new(accounts: Arc<Accounts>, sealer: Sealer) -> Result<Self, String> {
        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(30))
            // A redirect could carry the key to another host.
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .map_err(|error| error.to_string())?;
        Ok(Self {
            accounts,
            sealer,
            http,
            base_override: std::sync::RwLock::new(None),
        })
    }

    #[cfg(test)]
    pub(crate) fn send_everything_to(&self, base: &str) {
        *self.base_override.write().unwrap() = Some(base.to_string());
    }

    fn base(&self, service: &Service) -> String {
        self.base_override
            .read()
            .expect("base lock")
            .clone()
            .unwrap_or_else(|| service.base.to_string())
    }

    pub fn accounts(&self) -> &Accounts {
        &self.accounts
    }

    pub fn sealer(&self) -> &Sealer {
        &self.sealer
    }

    /// The name a key is sealed under: the tenant and the connection, so a sealed key moved
    /// to another row does not open.
    pub fn sealed_as(tenant: &str, name: &str) -> String {
        format!("connection:{tenant}:{name}")
    }

    async fn send(
        &self,
        service: &Service,
        key: &str,
        method: &str,
        path: &str,
        query: &[(String, String)],
        body: Option<&str>,
    ) -> Result<CallAnswer, BridgeError> {
        let method = method.to_ascii_uppercase();
        if !catalog::METHODS.contains(&method.as_str()) {
            return Err(refuse(
                "invalid",
                format!("{method:?}: a call is GET, POST, PUT, PATCH or DELETE"),
            ));
        }
        let url = catalog::target(&self.base(service), path, query)
            .map_err(|why| refuse("invalid", why))?;
        let mut request = self.http.request(
            reqwest::Method::from_bytes(method.as_bytes()).expect("a known method"),
            &url,
        );
        for (name, value) in catalog::headers(service, key) {
            request = request.header(name, value);
        }
        if let Some(body) = body {
            request = request
                .header("content-type", "application/json")
                .body(body.to_string());
        }
        let response = request.send().await.map_err(|error| {
            refuse(
                "service_unreachable",
                catalog::redact(&format!("{}: {error}", service.title), key),
            )
        })?;
        let status = response.status().as_u16();
        let content_type = response
            .headers()
            .get("content-type")
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        let bytes = response.bytes().await.map_err(|error| {
            refuse(
                "service_unreachable",
                catalog::redact(&error.to_string(), key),
            )
        })?;
        let truncated = bytes.len() > MAX_ANSWER;
        let text = String::from_utf8_lossy(&bytes[..bytes.len().min(MAX_ANSWER)]).into_owned();
        let text = catalog::redact(&text, key);
        let body = if !truncated && content_type.as_deref().is_some_and(|t| t.contains("json")) {
            serde_json::from_str(&text).unwrap_or(Value::String(text))
        } else {
            Value::String(text)
        };
        Ok(CallAnswer {
            status,
            content_type,
            body,
            truncated,
        })
    }

    /// Whether `key` works on `service`: its check call answers 2xx. What the service said
    /// when it does not, with the key taken out.
    pub async fn check(&self, service: &Service, key: &str) -> Result<(), String> {
        let (method, path, body) = service.check;
        let limited = |answer: &CallAnswer| {
            service.limited.is_some_and(|(status, word)| {
                answer.status == status && answer.body.to_string().contains(word)
            })
        };
        match self.send(service, key, method, path, &[], body).await {
            Ok(answer) if (200..300).contains(&answer.status) || limited(&answer) => Ok(()),
            Ok(answer) if matches!(answer.status, 401 | 403) => Err(format!(
                "{} refused this key ({}). Make a new one at {}.",
                service.title, answer.status, service.keys_at
            )),
            Ok(answer) => Err(format!(
                "{} answered {} to the check.",
                service.title, answer.status
            )),
            Err(error) => Err(error.message),
        }
    }

    /// A call through the tenant's connection `name`.
    pub async fn call(&self, tenant: &str, input: &CallIn) -> Result<CallAnswer, BridgeError> {
        let stored = self
            .accounts
            .connection(tenant, &input.connection)
            .await?
            .ok_or_else(|| {
                refuse(
                    "not_found",
                    format!(
                        "no connection {:?}: connections lists them; a person adds one on {ADD_PATH}",
                        input.connection
                    ),
                )
            })?;
        let service = catalog::find(&stored.service).ok_or_else(|| {
            refuse(
                "invalid",
                "this connection's service is not offered any more",
            )
        })?;
        let key = self
            .sealer
            .open_value(&Self::sealed_as(tenant, &stored.name), &stored.sealed_key)
            .ok_or_else(|| {
                refuse(
                    "connection_key",
                    "this connection's key cannot be opened on this hub; add it again",
                )
            })?;
        let body = match &input.body {
            Some(body) => {
                let text =
                    serde_json::to_string(body).map_err(|e| refuse("invalid", e.to_string()))?;
                if text.len() > MAX_BODY {
                    return Err(refuse("invalid", "a body is at most 1 MiB"));
                }
                Some(text)
            }
            None => None,
        };
        let query: Vec<(String, String)> = input
            .query
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let answer = self
            .send(
                service,
                &key,
                &input.method,
                &input.path,
                &query,
                body.as_deref(),
            )
            .await?;
        if let Err(error) = self.accounts.touch_connection(tenant, &stored.name).await {
            eprintln!("devagotchi hub: connection last used: {error}");
        }
        Ok(answer)
    }

    /// One email through the tenant's Resend connection: the one named, else its only one.
    /// The same call as `call` (`POST /emails`), shaped and checked first, and Resend's id
    /// back; a refusal from Resend is `email_refused` with what Resend said.
    pub async fn send_email(
        &self,
        tenant: &str,
        input: &EmailSendIn,
    ) -> Result<EmailSent, BridgeError> {
        let one_line = |text: &str, most: usize| {
            !text.trim().is_empty() && text.len() <= most && !text.chars().any(char::is_control)
        };
        if !one_line(&input.from, 320) || !input.from.contains('@') {
            return Err(refuse("invalid", "from is one address, or Name <address>"));
        }
        if input.to.is_empty()
            || input.to.len() > MAX_RECIPIENTS
            || !input
                .to
                .iter()
                .all(|to| one_line(to, 320) && to.contains('@'))
        {
            return Err(refuse(
                "invalid",
                format!("to is 1 to {MAX_RECIPIENTS} addresses"),
            ));
        }
        if !one_line(&input.subject, 998) {
            return Err(refuse("invalid", "subject is one line"));
        }
        if input.text.trim().is_empty() && input.html.trim().is_empty() {
            return Err(refuse("invalid", "give text, html, or both"));
        }
        let name = self.resend_connection(tenant, &input.connection).await?;
        let mut body = serde_json::json!({
            "from": input.from.trim(),
            "to": input.to.iter().map(|to| to.trim()).collect::<Vec<_>>(),
            "subject": input.subject,
        });
        for (field, value) in [("text", &input.text), ("html", &input.html)] {
            if !value.trim().is_empty() {
                body[field] = Value::String(value.clone());
            }
        }
        let sent = CallIn {
            connection: name.clone(),
            method: "POST".into(),
            path: "/emails".into(),
            query: Default::default(),
            body: Some(body),
        };
        let answer = self.call(tenant, &sent).await?;
        if !(200..300).contains(&answer.status) {
            let said = answer
                .body
                .get("message")
                .and_then(Value::as_str)
                .unwrap_or("it gave no reason");
            return Err(refuse(
                "email_refused",
                format!("Resend refused the email ({}): {said}", answer.status),
            ));
        }
        let id = answer
            .body
            .get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| refuse("email_refused", "Resend answered without an email id"))?;
        Ok(EmailSent {
            connection: name,
            id: id.to_string(),
        })
    }

    /// The Resend connection an email goes through: `named`, which must be one, else the
    /// tenant's only one.
    async fn resend_connection(&self, tenant: &str, named: &str) -> Result<String, BridgeError> {
        let all = self.accounts.connections(tenant).await?;
        let resend: Vec<&str> = all
            .iter()
            .filter(|c| c.service == "resend")
            .map(|c| c.name.as_str())
            .collect();
        match (named.trim(), resend.as_slice()) {
            ("", []) => Err(refuse(
                "not_connected",
                format!(
                    "this account connected no Resend: a person adds one on {ADD_PATH}, with a Resend key"
                ),
            )),
            ("", [one]) => Ok(one.to_string()),
            ("", many) => Err(refuse(
                "invalid",
                format!(
                    "this account has {} Resend connections: name one in connection ({})",
                    many.len(),
                    many.join(", ")
                ),
            )),
            (name, _) if resend.contains(&name) => Ok(name.to_string()),
            (name, _) if all.iter().any(|c| c.name == name) => Err(refuse(
                "invalid",
                format!("{name:?} is not a Resend connection"),
            )),
            (name, _) => Err(refuse(
                "not_found",
                format!("no connection {name:?}: connections lists them"),
            )),
        }
    }

    /// The tenant's connections, as an agent sees them.
    pub async fn view(
        &self,
        tenant: &str,
        public_url: &str,
    ) -> Result<ConnectionsView, BridgeError> {
        let connections = self
            .accounts
            .connections(tenant)
            .await?
            .into_iter()
            .map(|c| ConnectionView {
                title: catalog::find(&c.service)
                    .map(|s| s.title.to_string())
                    .unwrap_or_else(|| c.service.clone()),
                name: c.name,
                service: c.service,
                last_used_at: c.last_used_at,
            })
            .collect();
        Ok(ConnectionsView {
            connections,
            add_at: format!("{}{ADD_PATH}", public_url.trim_end_matches('/')),
        })
    }
}
