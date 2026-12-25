//! `connection_add` as an AI calls it, and its answer from the person's page. No key passes
//! through here on its way to an AI: an AI's call holds none, and the person's answer goes to
//! `Connections::add`, which checks it with the service and seals it.

use std::collections::{BTreeMap, BTreeSet};

use devagotchi_contracts::{BridgeError, NeedClass, SecretSet};

use super::super::catalog::Service;
use super::super::model::{ConnectionAdd, ConnectionAddAnswer, ConnectionAddCall, ConnectionAdded};
use super::super::{Connections, refuse};
use crate::agenticff::input::service::{self as input, Ask, Inputs, rfc3339};
use crate::agenticff::input::store::{Answer, StoredNeed};
use crate::engine::system::now_secs;
use crate::identity::Subject;

/// The action that adds a connection, by its tool's name.
pub(in crate::connections) const CONNECTION_ADD: &str =
    super::super::http::CONNECTIONS_ADD.audit_name();
/// The field the key is asked as: `ConnectionAdd.key`.
const KEY: &str = "key";

/// What the key is, in words: `Resend (email) key`.
fn label(service: &Service) -> String {
    format!("{} key", service.title)
}

/// A field the request was given, by its name; empty when it has none.
fn given<'a>(given: &'a BTreeMap<String, String>, field: &str) -> &'a str {
    given.get(field).map_or("", String::as_str)
}

impl Connections {
    /// `connection_add`, for `subject` in `tenant`: with `request`, where that request stands
    /// (still waiting: the same `needs_input`; answered: the connection, its key only as set);
    /// with a Vaultix `reference`, the connection added at once, as the screen adds it; else a
    /// request for the key, and `needs_input` with the page on this hub (`public_url`).
    pub async fn ask_add(
        &self,
        subject: &Subject,
        tenant: &str,
        call: &ConnectionAddCall,
        public_url: &str,
    ) -> Result<ConnectionAddAnswer, BridgeError> {
        let service = Self::service(&call.service)?;
        let name = Self::name_for(service, &call.name)?;
        let (reference, request) = (call.reference.trim(), call.request.trim());
        if !request.is_empty() {
            if !reference.is_empty() {
                return Err(refuse(
                    "invalid_request",
                    "Give `request` to see where it stands, or `reference` to add, not both.",
                ));
            }
            return self
                .where_it_stands(subject, tenant, service, name, request, public_url)
                .await;
        }
        if !reference.is_empty() {
            let added = ConnectionAdd {
                service: service.id.to_string(),
                name: name.to_string(),
                key: String::new(),
                reference: reference.to_string(),
                request: String::new(),
            };
            let recorded = self.add(tenant, &subject.id, &added).await?;
            return self
                .added(tenant, name, Vec::new(), recorded, public_url)
                .await;
        }
        let ask = Ask {
            action: CONNECTION_ADD,
            summary: format!("Connect {} as {name}", service.title),
            message: format!(
                "I need your {} key. Open the link signed in to this hub and paste it there: it goes to the hub's sealed store, never to me.",
                service.title
            ),
            given: BTreeMap::from([
                ("service".to_string(), service.id.to_string()),
                ("name".to_string(), name.to_string()),
            ]),
            needs: vec![StoredNeed {
                field: KEY.to_string(),
                class: NeedClass::Secret,
                question: format!("Your {} key", service.title),
                choices: Vec::new(),
                hint: service.key_hint.to_string(),
                link: Some(service.keys_at.to_string()),
            }],
        };
        Inputs::new(self.accounts())
            .ask(subject, tenant, ask, public_url)
            .await
            .map(ConnectionAddAnswer::Asked)
    }

    /// Where `subject`'s request `id` to connect `service` as `name` stands.
    async fn where_it_stands(
        &self,
        subject: &Subject,
        tenant: &str,
        service: &Service,
        name: &str,
        id: &str,
        public_url: &str,
    ) -> Result<ConnectionAddAnswer, BridgeError> {
        let request = Inputs::new(self.accounts()).of(subject, tenant, id).await?;
        if request.action != CONNECTION_ADD
            || given(&request.given, "service") != service.id
            || given(&request.given, "name") != name
        {
            return Err(refuse(
                "invalid_request",
                format!(
                    "Request {id} is not for connecting {} as {name}.",
                    service.id
                ),
            ));
        }
        match request.answer {
            Some(answer) => {
                self.added(tenant, name, answer.secrets, answer.recorded, public_url)
                    .await
            }
            None if request.expires_at <= now_secs() => Err(input::expired()),
            None => Ok(ConnectionAddAnswer::Asked(input::waiting(
                &request, public_url,
            ))),
        }
    }

    /// The connection `name` as `connections` lists it, with `secrets` and what was recorded.
    async fn added(
        &self,
        tenant: &str,
        name: &str,
        secrets: Vec<SecretSet>,
        recorded: String,
        public_url: &str,
    ) -> Result<ConnectionAddAnswer, BridgeError> {
        let connection = self
            .view(tenant, public_url)
            .await?
            .connections
            .into_iter()
            .find(|connection| connection.name == name)
            .ok_or_else(|| {
                refuse(
                    "connection_not_found",
                    format!("No connection {name:?} on this account: it was removed since."),
                )
            })?;
        Ok(ConnectionAddAnswer::Added(ConnectionAdded {
            connection,
            secrets,
            recorded,
        }))
    }

    /// When the key a request would set is kept already: the connection it names, of the
    /// service it names, holds a sealed key (not a Vaultix reference). When it was set.
    async fn kept_key(
        &self,
        tenant: &str,
        given: &BTreeMap<String, String>,
    ) -> Result<Option<u64>, BridgeError> {
        let (service, name) = (self::given(given, "service"), self::given(given, "name"));
        Ok(self
            .accounts()
            .connection(tenant, name)
            .await?
            .filter(|stored| {
                stored.service == service
                    && stored.secret_ref.is_none()
                    && !stored.sealed_key.is_empty()
            })
            .map(|stored| stored.updated_at))
    }

    /// The secret fields of an add request whose value is kept already: an empty answer keeps
    /// it (`.ai/identity/patterns/identity-and-config.md` rule 5).
    pub async fn kept_for(
        &self,
        tenant: &str,
        given: &BTreeMap<String, String>,
    ) -> Result<BTreeSet<String>, BridgeError> {
        Ok(match self.kept_key(tenant, given).await? {
            Some(_) => BTreeSet::from([KEY.to_string()]),
            None => BTreeSet::new(),
        })
    }

    /// Finish an add request the person answered, as `by`: the key added exactly as the screen
    /// adds it (checked with the service, then sealed), or, left empty, the one kept already
    /// kept. What was recorded, and the key only as set.
    pub async fn answer_add(
        &self,
        tenant: &str,
        by: &str,
        request: &BTreeMap<String, String>,
        answers: &BTreeMap<String, String>,
    ) -> Result<Answer, BridgeError> {
        let service = Self::service(given(request, "service"))?;
        let name = Self::name_for(service, given(request, "name"))?;
        let key = answers.get(KEY).map_or("", |key| key.trim());
        if key.is_empty() {
            let set_at = self.kept_key(tenant, request).await?.ok_or_else(|| {
                refuse(
                    "input_missing",
                    format!("Answer this first: Your {} key", service.title),
                )
            })?;
            return Ok(Answer {
                recorded: format!("{name}: {}, its key kept", service.id),
                secrets: vec![SecretSet::new(KEY, label(service), rfc3339(set_at))],
            });
        }
        let added = ConnectionAdd {
            service: service.id.to_string(),
            name: name.to_string(),
            key: key.to_string(),
            reference: String::new(),
            request: String::new(),
        };
        let recorded = self.add(tenant, by, &added).await?;
        // When the stored key was set, as a later "kept" answer reports it: the row's own time,
        // never a second reading of the clock, which can fall in the next second.
        let set_at = self
            .accounts()
            .connection(tenant, name)
            .await?
            .map_or_else(now_secs, |stored| stored.updated_at);
        Ok(Answer {
            recorded,
            secrets: vec![SecretSet::new(KEY, label(service), rfc3339(set_at))],
        })
    }

    /// The place and target of the audit line for answering an add request: the line the
    /// screen's button and the tool write for the same connection.
    pub fn line_of(request: &BTreeMap<String, String>) -> (String, String) {
        Self::line(given(request, "service"), given(request, "name"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_service_is_named_and_its_key_labelled_from_the_catalog() {
        let resend = crate::connections::catalog::find("resend").unwrap();
        assert_eq!(label(resend), "Resend (email) key");
        let request = BTreeMap::from([
            ("service".to_string(), "resend".to_string()),
            ("name".to_string(), "resend-staging".to_string()),
        ]);
        assert_eq!(
            Connections::line_of(&request),
            ("resend-staging".to_string(), "resend".to_string())
        );
        assert_eq!(
            Connections::line(" resend ", ""),
            ("resend".to_string(), "resend".to_string())
        );
    }
}
