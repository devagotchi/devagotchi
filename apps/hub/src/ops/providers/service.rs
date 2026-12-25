//! Providers' operations: the one owner every interface (HTTP, MCP, the command line) calls.
//! A provider's account is connected only once its credentials pass the provider's own check
//! (when it has one), its secrets are sealed under their own names and never answered, and the
//! first account of a kind is the one that kind uses.

use std::collections::BTreeMap;
use std::sync::{Arc, RwLock};

use devagotchi_contracts::{BridgeError, BridgeResult};
use devagotchi_providers::{Kind, Provider};

use super::check::{self, Verdict};
use super::model::{
    CheckResult, ProviderAccountView, ProviderConnect, SecretHint, account_id, is_account_id,
    label_for, seal_name,
};
use super::store::{self, Row};
use crate::engine::store::{Store, secs, transaction, unsecs};
use crate::engine::system::now_secs;
use crate::identity::Sealer;

fn refuse(code: &str, message: impl Into<String>) -> BridgeError {
    BridgeError::new(code, message)
}

/// The hub's providers: its own accounts at the catalog's providers.
pub struct Providers {
    store: Store,
    sealer: Sealer,
    http: reqwest::Client,
    /// Tests send every check to a stand-in here.
    base_override: RwLock<Option<String>>,
}

/// The account a kind uses, opened: as the operator sees it, its provider, and its credentials
/// by id. Holds secrets: never printed (no `Debug`).
pub struct InUse {
    pub account: ProviderAccountView,
    pub provider: &'static Provider,
    pub credentials: BTreeMap<String, String>,
}

/// A secret as kept in `providers_accounts.secrets`.
#[derive(serde::Serialize, serde::Deserialize)]
struct Sealed {
    sealed: String,
    hint: String,
}

impl Providers {
    pub fn new(store: Store, sealer: Sealer) -> Result<Arc<Self>, String> {
        let http = super::vendor::client()?;
        Ok(Arc::new(Self {
            store,
            sealer,
            http,
            base_override: RwLock::new(None),
        }))
    }

    #[cfg(test)]
    pub(crate) fn send_checks_to(&self, base: &str) {
        *self.base_override.write().expect("base lock") = Some(base.to_string());
    }

    fn base_override(&self) -> Option<String> {
        self.base_override.read().expect("base lock").clone()
    }

    /// Every connected account, as the operator sees it: settings, and secrets as hints only.
    pub async fn list(&self) -> BridgeResult<Vec<ProviderAccountView>> {
        let rows = transaction!(&self.store, |connection| {
            Ok(store::list(connection).await?)
        })?;
        Ok(rows.iter().filter_map(view).collect())
    }

    /// Connect an account at a provider: its credentials checked by the provider first (when
    /// it has a check), then kept with each secret sealed. The first account of its kind is the
    /// one in use. Refused with nothing kept: `unknown_provider`, `invalid_credentials`,
    /// `invalid_label`, `label_taken`, `credentials_refused`, `check_failed`.
    pub async fn connect(
        &self,
        by: &str,
        input: &ProviderConnect,
    ) -> BridgeResult<(ProviderAccountView, CheckResult)> {
        let provider =
            devagotchi_providers::find(input.kind, input.provider.trim()).ok_or_else(|| {
                let offered: Vec<&str> = devagotchi_providers::of_kind(input.kind)
                    .map(|provider| provider.id.as_str())
                    .collect();
                refuse(
                    "unknown_provider",
                    format!(
                        "Pick a provider from the {} catalog: {}.",
                        input.kind.label(),
                        offered.join(", ")
                    ),
                )
            })?;
        let label = label_for(input.label.as_deref(), &provider.name)
            .map_err(|why| refuse("invalid_label", why))?;
        let values = credentials_of(provider, &input.credentials)?;
        let now = now_secs();
        let verdict = check::run(
            &self.http,
            provider,
            &values,
            self.base_override().as_deref(),
        )
        .await;
        let result = match verdict {
            Verdict::Accepted(message) | Verdict::Unchecked(message) => CheckResult {
                ok: true,
                message,
                at: now,
            },
            Verdict::Refused(message) => return Err(refuse("credentials_refused", message)),
            Verdict::Failed(message) => return Err(refuse("check_failed", message)),
        };
        let id = account_id(crate::engine::system::random::<16>());
        let mut settings = BTreeMap::new();
        let mut secrets = BTreeMap::new();
        for credential in &provider.credentials {
            let Some(value) = values.get(&credential.id) else {
                continue;
            };
            if credential.secret {
                let sealed = Sealed {
                    sealed: self.sealer.seal(&seal_name(&id, &credential.id), value),
                    hint: crate::engine::outbound::hint(value),
                };
                secrets.insert(credential.id.clone(), sealed);
            } else {
                settings.insert(credential.id.clone(), value.clone());
            }
        }
        let row = Row {
            id: id.clone(),
            kind: provider.kind.as_str().to_string(),
            provider: provider.id.clone(),
            label: label.clone(),
            settings: serde_json::to_string(&settings).expect("settings as JSON"),
            secrets: serde_json::to_string(&secrets).expect("secrets as JSON"),
            in_use: false,
            checked_at: Some(secs(now)),
            check_ok: Some(result.ok),
            check_message: Some(result.message.clone()),
            created_by: by.to_string(),
            created_at: secs(now),
        };
        let kept = transaction!(&self.store, |connection| {
            let existing = store::list(connection).await?;
            if existing
                .iter()
                .any(|other| other.kind == row.kind && other.label == row.label)
            {
                return Err(refuse(
                    "label_taken",
                    format!(
                        "A {} account is called {label} already; give this one another name.",
                        provider.kind.label()
                    ),
                )
                .into());
            }
            let first = !existing.iter().any(|other| other.kind == row.kind);
            store::insert(
                connection,
                &Row {
                    in_use: first,
                    ..row.clone()
                },
            )
            .await?;
            store::record_check(connection, &id, result.ok, &result.message, secs(now)).await?;
            Ok(store::get(connection, &id).await?)
        })?;
        let view = kept
            .as_ref()
            .and_then(view)
            .ok_or_else(|| refuse("account_store", "the account was not kept"))?;
        Ok((view, result))
    }

    /// Ask the provider again whether an account's credentials work, and keep what it said.
    pub async fn check(&self, id: &str) -> BridgeResult<CheckResult> {
        let row = self.row(id).await?;
        let provider = provider_of(&row)?;
        let values = self.open(&row)?;
        let now = now_secs();
        let verdict = check::run(
            &self.http,
            provider,
            &values,
            self.base_override().as_deref(),
        )
        .await;
        let (ok, message) = match verdict {
            Verdict::Accepted(message) | Verdict::Unchecked(message) => (true, message),
            Verdict::Refused(message) | Verdict::Failed(message) => (false, message),
        };
        transaction!(&self.store, |connection| {
            Ok(store::record_check(connection, id, ok, &message, secs(now)).await?)
        })?;
        Ok(CheckResult {
            ok,
            message,
            at: now,
        })
    }

    /// Make an account the one its kind uses.
    pub async fn put_in_use(&self, id: &str) -> BridgeResult<ProviderAccountView> {
        let row = self.row(id).await?;
        let now = secs(now_secs());
        transaction!(&self.store, |connection| {
            Ok(store::put_in_use(connection, &row.kind, id, now).await?)
        })?;
        let row = self.row(id).await?;
        view(&row).ok_or_else(|| refuse("account_store", "the account could not be read"))
    }

    /// Forget an account and its sealed secrets. Another account of its kind is not put in use
    /// in its place: the operator chooses.
    pub async fn disconnect(&self, id: &str) -> BridgeResult<ProviderAccountView> {
        let row = self.row(id).await?;
        let gone = view(&row);
        transaction!(&self.store, |connection| {
            Ok(store::delete(connection, id).await?)
        })?;
        gone.ok_or_else(|| refuse("account_store", "the account could not be read"))
    }

    /// The account a kind uses, with its credentials opened, for the domain that sends through
    /// it (mail, text messages, DNS, telemetry).
    pub async fn in_use(&self, kind: Kind) -> BridgeResult<Option<InUse>> {
        let rows = transaction!(&self.store, |connection| {
            Ok(store::list(connection).await?)
        })?;
        let Some(row) = rows
            .into_iter()
            .find(|row| row.in_use && row.kind == kind.as_str())
        else {
            return Ok(None);
        };
        let account =
            view(&row).ok_or_else(|| refuse("account_store", "the account could not be read"))?;
        Ok(Some(InUse {
            account,
            provider: provider_of(&row)?,
            credentials: self.open(&row)?,
        }))
    }

    async fn row(&self, id: &str) -> BridgeResult<Row> {
        if !is_account_id(id) {
            return Err(not_found());
        }
        transaction!(&self.store, |connection| {
            Ok(store::get(connection, id).await?)
        })?
        .ok_or_else(not_found)
    }

    /// An account's credentials: its settings and its secrets opened.
    fn open(&self, row: &Row) -> BridgeResult<BTreeMap<String, String>> {
        let mut values: BTreeMap<String, String> =
            serde_json::from_str(&row.settings).unwrap_or_default();
        let secrets: BTreeMap<String, Sealed> =
            serde_json::from_str(&row.secrets).unwrap_or_default();
        for (credential, sealed) in secrets {
            let value = self
                .sealer
                .open_value(&seal_name(&row.id, &credential), &sealed.sealed)
                .ok_or_else(|| {
                    refuse(
                        "secret_unreadable",
                        format!(
                            "The hub cannot open the {credential} it keeps for {}: its key changed. Disconnect and connect it again.",
                            row.label
                        ),
                    )
                })?;
            values.insert(credential, value);
        }
        Ok(values)
    }
}

fn not_found() -> BridgeError {
    refuse("account_not_found", "No provider account has that id.")
}

fn provider_of(row: &Row) -> BridgeResult<&'static Provider> {
    Kind::parse(&row.kind)
        .and_then(|kind| devagotchi_providers::find(kind, &row.provider))
        .ok_or_else(|| {
            refuse(
                "unknown_provider",
                format!(
                    "{} is no longer in the catalog; disconnect it.",
                    row.provider
                ),
            )
        })
}

/// The credentials given for `provider`: each one it asks for, none it does not, every one it
/// needs present (its default when one is left empty), one of its choices when it has them, each
/// on one line and at most 4096 characters.
fn credentials_of(
    provider: &Provider,
    given: &BTreeMap<String, String>,
) -> BridgeResult<BTreeMap<String, String>> {
    let invalid = |message: String| refuse("invalid_credentials", message);
    for name in given.keys() {
        if !provider
            .credentials
            .iter()
            .any(|credential| &credential.id == name)
        {
            return Err(invalid(format!(
                "{} takes no credential called {name}.",
                provider.name
            )));
        }
    }
    let mut values = BTreeMap::new();
    for credential in &provider.credentials {
        let value = given
            .get(&credential.id)
            .map(|value| value.trim())
            .filter(|value| !value.is_empty())
            .or(credential.default.as_deref())
            .unwrap_or("");
        if !credential.choices.is_empty()
            && !value.is_empty()
            && !credential.choices.iter().any(|choice| choice == value)
        {
            return Err(invalid(format!(
                "The {} is one of {}.",
                credential.label,
                credential.choices.join(", ")
            )));
        }
        if value.is_empty() {
            if credential.optional {
                continue;
            }
            return Err(invalid(format!(
                "{} needs its {}.",
                provider.name, credential.label
            )));
        }
        if value.chars().count() > 4096 || value.chars().any(char::is_control) {
            return Err(invalid(format!(
                "The {} is one line of at most 4096 characters.",
                credential.label
            )));
        }
        values.insert(credential.id.clone(), value.to_string());
    }
    Ok(values)
}

/// A row as the operator sees it; `None` for one whose kind or provider the catalog lost.
fn view(row: &Row) -> Option<ProviderAccountView> {
    let provider = provider_of(row).ok()?;
    let settings: BTreeMap<String, String> =
        serde_json::from_str(&row.settings).unwrap_or_default();
    let secrets: BTreeMap<String, Sealed> = serde_json::from_str(&row.secrets).unwrap_or_default();
    Some(ProviderAccountView {
        id: row.id.clone(),
        kind: provider.kind,
        provider: provider.id.clone(),
        provider_name: provider.name.clone(),
        label: row.label.clone(),
        settings,
        secrets: secrets
            .into_iter()
            .map(|(credential, sealed)| SecretHint {
                credential,
                hint: sealed.hint,
            })
            .collect(),
        in_use: row.in_use,
        check: match (row.checked_at, row.check_ok, &row.check_message) {
            (Some(at), Some(ok), Some(message)) => Some(CheckResult {
                ok,
                message: message.clone(),
                at: unsecs(at),
            }),
            _ => None,
        },
        created_at: unsecs(row.created_at),
    })
}
