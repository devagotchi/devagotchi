//! The one owner of a connection's calls (G1): checking a key against its service, calling a
//! service through a tenant's connection with the key attached and taken out of the answer,
//! and the list an agent sees. Every surface (MCP, the page) calls these.

use std::{sync::Arc, time::Duration};

use devagotchi_contracts::BridgeError;
use serde_json::Value;

use super::catalog::{self, Service};
use super::model::{
    ADD_PATH, CALL_PATH, CallAnswer, CallIn, ConnectionAdd, ConnectionRow, ConnectionView,
    ConnectionsAnswer, ConnectionsView, KEYS_PATH, ServiceOffer,
};
use super::store::{Held, StoredConnection};
use super::vaultix::Reference;
use crate::engine::outbound;
use crate::identity::{Sealer, accounts::Accounts};

/// The longest answer a call returns; more is cut, and says so.
const MAX_ANSWER: usize = 256 * 1024;
/// The largest body a call may send.
const MAX_BODY: usize = 1024 * 1024;
/// The longest key a connection keeps.
const MAX_KEY: usize = 4096;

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

    /// Where a test sends a connection's mail (`email_send`); none on a running hub.
    pub(crate) fn mail_base(&self) -> Option<String> {
        self.base_override.read().expect("base lock").clone()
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

    /// The key the connections' secrets are sealed with: their keys, and the hub's Vaultix
    /// machine identity's client secret.
    pub fn sealer(&self) -> &Sealer {
        &self.sealer
    }

    /// The client every call goes out on: no redirect followed, a deadline on each.
    pub(super) fn http(&self) -> &reqwest::Client {
        &self.http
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
        let url = outbound::target(&self.base(service), path, query)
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
                outbound::redact(&format!("{}: {error}", service.title), key),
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
                outbound::redact(&error.to_string(), key),
            )
        })?;
        let truncated = bytes.len() > MAX_ANSWER;
        let text = String::from_utf8_lossy(&bytes[..bytes.len().min(MAX_ANSWER)]).into_owned();
        let text = outbound::redact(&text, key);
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

    /// Whether `key` works on `service`: its check call answers 2xx (or the answer its
    /// catalog entry says a limited key gets). When not: `key_refused` (401 or 403),
    /// `check_failed` (any other answer) or `service_unreachable`, the key taken out.
    pub async fn check(&self, service: &Service, key: &str) -> Result<(), BridgeError> {
        let (method, path, body) = service.check;
        let limited = |answer: &CallAnswer| {
            service.limited.is_some_and(|(status, word)| {
                answer.status == status && answer.body.to_string().contains(word)
            })
        };
        match self.send(service, key, method, path, &[], body).await {
            Ok(answer) if (200..300).contains(&answer.status) || limited(&answer) => Ok(()),
            Ok(answer) if matches!(answer.status, 401 | 403) => Err(refuse(
                "key_refused",
                format!(
                    "{} refused this key ({}). Make a new one at {}.",
                    service.title, answer.status, service.keys_at
                ),
            )),
            Ok(answer) => Err(refuse(
                "check_failed",
                format!(
                    "{} answered {} to the check, so the key could not be proven.",
                    service.title, answer.status
                ),
            )),
            Err(error) => Err(error),
        }
    }

    /// The service `id` names in the catalog, or `unknown_service` with the ones it offers.
    pub(super) fn service(id: &str) -> Result<&'static Service, BridgeError> {
        catalog::find(id.trim()).ok_or_else(|| {
            let offered: Vec<&str> = catalog::CATALOG.iter().map(|s| s.id).collect();
            refuse(
                "unknown_service",
                format!("Pick a service from the list: {}.", offered.join(", ")),
            )
        })
    }

    /// A connection's name to `service`: `name`, or the service's id when it is empty; refused
    /// when it is not lowercase letters, digits and dashes.
    pub(super) fn name_for<'n>(service: &Service, name: &'n str) -> Result<&'n str, BridgeError> {
        let name = match name.trim() {
            "" => service.id,
            name => name,
        };
        if !crate::agenticff::valid_name(name) {
            return Err(refuse(
                "invalid_name",
                "A name is lowercase letters, digits and dashes, like resend or resend-staging.",
            ));
        }
        Ok(name)
    }

    /// The place and target of adding's one audit line, the same whichever door adds (the
    /// screen's button, the tool `connection_add`, the page that takes the key): the
    /// connection's name, the service's id when it has none, and the service.
    pub fn line(service: &str, name: &str) -> (String, String) {
        let service = service.trim();
        let name = match name.trim() {
            "" => service,
            name => name,
        };
        (name.to_string(), service.to_string())
    }

    /// Connect a service for the tenant: its key checked against the service first, then
    /// sealed under the tenant and the name, and kept with its last four characters; or a
    /// Vaultix reference, whose secret is read now for the check and kept nowhere (X5). A
    /// connection of the same name gets the new secret. What the account's chain recorded.
    /// `request` is an AI's, asking where its request stands (`connection_add`): refused here.
    pub async fn add(
        &self,
        tenant: &str,
        by: &str,
        input: &ConnectionAdd,
    ) -> Result<String, BridgeError> {
        if !input.request.trim().is_empty() {
            return Err(refuse(
                "invalid_request",
                "`request` asks connection_add where a request stands; to add, give the key.",
            ));
        }
        let service = Self::service(&input.service)?;
        let name = Self::name_for(service, &input.name)?;
        let (key, reference) = (input.key.trim(), input.reference.trim());
        if !reference.is_empty() {
            if !key.is_empty() {
                return Err(refuse(
                    "invalid_key",
                    "Give the key or a Vaultix reference, not both.",
                ));
            }
            let parsed =
                Reference::parse(reference).map_err(|why| refuse("invalid_reference", why))?;
            let value = self.vaultix_read(tenant, &parsed).await?;
            self.check(service, &value).await?;
            let reference = parsed.to_string();
            self.accounts
                .save_connection(tenant, by, name, service.id, Held::Vaultix(&reference))
                .await?;
            return Ok(format!("{name}: {} from Vaultix", service.id));
        }
        if key.len() < 8
            || key.len() > MAX_KEY
            || key.chars().any(|c| c.is_control() || c.is_whitespace())
        {
            return Err(refuse(
                "invalid_key",
                "Paste the whole key, with nothing around it.",
            ));
        }
        self.check(service, key).await?;
        let sealed = self.sealer.seal(&Self::sealed_as(tenant, name), key);
        let hint = outbound::hint(key);
        let held = Held::Sealed {
            key: &sealed,
            hint: &hint,
        };
        self.accounts
            .save_connection(tenant, by, name, service.id, held)
            .await?;
        Ok(format!("{name}: {}", service.id))
    }

    /// End the tenant's connection `name`. What the account's chain recorded.
    pub async fn remove(&self, tenant: &str, by: &str, name: &str) -> Result<String, BridgeError> {
        if self.accounts.remove_connection(tenant, by, name).await? {
            Ok(name.to_string())
        } else {
            Err(refuse(
                "connection_not_found",
                format!("No connection {name:?} on this account."),
            ))
        }
    }

    /// The tenant's connections as its person sees them, with the services they can add and
    /// where an app calls them on this hub (`public_url`).
    pub async fn list(
        &self,
        tenant: &str,
        public_url: &str,
    ) -> Result<ConnectionsAnswer, BridgeError> {
        let at = |secs: u64| {
            devagotchi_contracts::utc_rfc3339(
                std::time::UNIX_EPOCH + std::time::Duration::from_secs(secs),
            )
        };
        let connections = self
            .accounts
            .connections(tenant)
            .await?
            .into_iter()
            .map(|c| ConnectionRow {
                title: catalog::find(&c.service)
                    .map(|s| s.title.to_string())
                    .unwrap_or_else(|| c.service.clone()),
                created_at: at(c.created_at),
                last_used_at: c.last_used_at.map(at),
                name: c.name,
                service: c.service,
                hint: c.hint,
                reference: c.secret_ref,
            })
            .collect();
        let services = catalog::CATALOG
            .iter()
            .map(|s| ServiceOffer {
                id: s.id.to_string(),
                title: s.title.to_string(),
                keys_at: s.keys_at.to_string(),
                key_hint: s.key_hint.to_string(),
            })
            .collect();
        let hub = public_url.trim_end_matches('/');
        Ok(ConnectionsAnswer {
            connections,
            services,
            vaultix: self.vaultix_for(tenant).await?.is_some(),
            call_url: format!("{hub}{CALL_PATH}"),
            keys_url: format!("{hub}{KEYS_PATH}"),
        })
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
        let key = self.secret_of(tenant, &stored).await?;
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
            tracing::error!(target: "hub", "connection last used: {error}");
        }
        Ok(answer)
    }

    /// The tenant's connection `name`, for a call the hub makes for the tenant itself (its own
    /// domain's DNS records, `tenancy::address`): its service and its secret, which never leave
    /// the hub. Marked used.
    pub(crate) async fn secret_for(
        &self,
        tenant: &str,
        name: &str,
    ) -> Result<(String, String), BridgeError> {
        let stored = self
            .accounts
            .connection(tenant, name)
            .await?
            .ok_or_else(|| {
                refuse(
                    "connection_not_found",
                    format!("No connection {name:?} on this account."),
                )
            })?;
        let key = self.secret_of(tenant, &stored).await?;
        if let Err(error) = self.accounts.touch_connection(tenant, &stored.name).await {
            tracing::error!(target: "hub", "connection last used: {error}");
        }
        Ok((stored.service, key))
    }

    /// The secret a stored connection calls with: its key opened, or read from Vaultix now.
    async fn secret_of(
        &self,
        tenant: &str,
        stored: &StoredConnection,
    ) -> Result<String, BridgeError> {
        if let Some(reference) = &stored.secret_ref {
            let parsed = Reference::parse(reference).map_err(|why| {
                refuse(
                    "connection_key",
                    format!("this connection's Vaultix reference is damaged ({why}); add it again"),
                )
            })?;
            return self.vaultix_read(tenant, &parsed).await;
        }
        self.sealer
            .open_value(&Self::sealed_as(tenant, &stored.name), &stored.sealed_key)
            .ok_or_else(|| {
                refuse(
                    "connection_key",
                    "this connection's key cannot be opened on this hub; add it again",
                )
            })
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
