//! Each function the declaration names.

use std::collections::BTreeSet;

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::super::ask::CONNECTION_ADD;
use super::super::model::ON;
use super::super::store::StoredConnection;
use super::super::vaultix::SEALED_AS;
use super::super::{Connections, refuse};
use crate::agenticff::input::service::{Action, Answers};
use crate::agenticff::input::store::{Answer, StoredRequest};
use crate::clients::mcp::Hub;
use crate::commercial::extensions::HubHandle;
use crate::engine::database::model::Sealed;
use crate::engine::database::service::sealed;
use crate::engine::modules::model::{Condition, Health, Later};
use crate::identity::{Subject, accounts::Accounts};
use crate::ops::settings::store::StoredVaultix;

/// Adding a connection when an AI asked: the person's key finishes it.
pub(in crate::connections) const ADD: Action = Action {
    name: CONNECTION_ADD,
    kept,
    finish,
    line: |request| Connections::line_of(&request.given),
};

impl Connections {
    /// The refusal while the switch is off for `subject`; `None` when it is on.
    pub(in crate::connections) fn off(&self, hub: &Hub, subject: &Subject) -> Option<BridgeError> {
        let roles = self.accounts().authz().roles_of(&subject.id);
        let context = crate::ops::flags::http::context_of(hub, roles, Some(subject));
        if hub.config.flags().on(ON.key, &context) {
            return None;
        }
        let (refusal, message) = crate::ops::flags::http::why_off(ON.key);
        Some(BridgeError::new(refusal.code(), message))
    }
}

/// The hub's connections, on for `subject`.
fn open<'a>(hub: &'a Hub, subject: &Subject) -> BridgeResult<&'a Connections> {
    let connections = hub.connections.as_deref().ok_or_else(|| {
        refuse(
            "not_found",
            "This hub keeps no accounts of its own, so it holds no connections.",
        )
    })?;
    match connections.off(hub, subject) {
        Some(off) => Err(off),
        None => Ok(connections),
    }
}

fn kept<'a>(
    hub: &'a Hub,
    subject: &'a Subject,
    tenant: &'a str,
    request: &'a StoredRequest,
) -> Later<'a, BridgeResult<BTreeSet<String>>> {
    Box::pin(async move { open(hub, subject)?.kept_for(tenant, &request.given).await })
}

fn finish<'a>(
    hub: &'a Hub,
    subject: &'a Subject,
    tenant: &'a str,
    request: &'a StoredRequest,
    answers: &'a Answers,
) -> Later<'a, BridgeResult<Answer>> {
    Box::pin(async move {
        open(hub, subject)?
            .answer_add(tenant, &subject.id, &request.given, answers)
            .await
    })
}

/// Whether connections can be read at all: the one thing every call needs.
pub(in crate::connections) fn check(hub: &HubHandle) -> Later<'_, Health> {
    Box::pin(async move {
        let Some(connections) = &hub.state().hub.connections else {
            return Health::of(
                Condition::NotSetUp,
                "This hub keeps no accounts of its own, so nobody can connect a service.",
            );
        };
        let accounts = connections.accounts();
        let read = match accounts.home_tenant().await {
            Ok(home) => accounts.connections(&home).await,
            Err(error) => Err(error),
        };
        match read {
            Ok(_) => Health::working(),
            Err(error) => {
                tracing::error!(target: "hub", code = %error.code, "connections: their check: {}", error.message);
                Health::of(
                    Condition::Failing,
                    "The hub could not read its connections from its database. Service › Errors has the cause.",
                )
            }
        }
    })
}

/// The service's own sealed secrets here: its Vaultix machine identity, and the keys its own
/// space connected. A customer's are theirs (ADR 0003): never listed for staff.
pub(in crate::connections) fn vault(accounts: &Accounts) -> Later<'_, BridgeResult<Vec<Sealed>>> {
    Box::pin(async move {
        let mut secrets = Vec::new();
        if let Some(vaultix) = accounts.stored_vaultix().await? {
            secrets.extend(sealed_vaultix(&vaultix));
        }
        let home = accounts.home_tenant().await?;
        for connection in accounts.connections(&home).await? {
            secrets.extend(sealed_connection(&home, &connection));
        }
        Ok(secrets)
    })
}

/// The hub's machine identity at Vaultix: its client secret, kept with the hub's settings.
pub(super) fn sealed_vaultix(vaultix: &StoredVaultix) -> Option<Sealed> {
    (!vaultix.sealed_secret.is_empty()).then(|| {
        sealed(
            "connections",
            "vaultix_secret",
            &vaultix.url,
            "hub_settings",
            SEALED_AS.to_string(),
        )
    })
}

/// A key the service's own space keeps for an outside service; none when Vaultix holds it.
pub(super) fn sealed_connection(tenant: &str, connection: &StoredConnection) -> Option<Sealed> {
    (!connection.sealed_key.is_empty()).then(|| Sealed {
        sealed_at: Some(connection.updated_at),
        hint: (!connection.hint.is_empty()).then(|| connection.hint.clone()),
        ..sealed(
            "connections",
            "connection_key",
            &connection.name,
            "connector_keys",
            Connections::sealed_as(tenant, &connection.name),
        )
    })
}
