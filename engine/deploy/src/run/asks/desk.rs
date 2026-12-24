//! The desk's side of a run's secrets: the source they are kept in (`devagotchi_vault::source`,
//! the one seam; the local store until the person has Vaultix), read and written on the blocking
//! pool (the keychain and the disk), each answer marked with whether a secret is saved, and a
//! refusal in the source's own words, never a value.

use std::sync::Arc;

use devagotchi_vault::{
    name::{Folder, Name},
    reference::Reference,
    refusal::VaultError,
    source::{Listed, SecretSource},
};
use zeroize::Zeroizing;

use super::super::desk::{Desk, now};
use super::super::model::{Refusal, RunView};
use crate::secret::SecretAsk;

fn no_source() -> Refusal {
    Refusal::new(
        "deploy_no_vault",
        "This run has nowhere to keep a secret.",
        "Save it in a terminal on this computer instead: devagotchi secret set REFERENCE.",
    )
}

fn from_vault(error: VaultError) -> Refusal {
    Refusal::new(
        error.code,
        error.message,
        "Fix what it says, then type it again.",
    )
}

impl Desk {
    fn source_now(&self) -> Result<Arc<dyn SecretSource>, Refusal> {
        self.secrets.get().cloned().ok_or_else(no_source)
    }

    /// What the source keeps, references and times only, read on the blocking pool.
    async fn kept(&self) -> Result<Vec<Listed>, Refusal> {
        let Some(source) = self.secrets.get().cloned() else {
            return Ok(Vec::new());
        };
        tokio::task::spawn_blocking(move || source.list())
            .await
            .map_err(|error| Refusal::new("unavailable", error.to_string(), "Try again."))?
            .map_err(from_vault)
    }

    /// `view`, each secret it asks for marked with when it was saved, when it is.
    pub(in crate::run) async fn marked(&self, mut view: RunView) -> Result<RunView, Refusal> {
        let asks = view.steps.iter().any(|s| s.secret.is_some()) || !view.secrets.is_empty();
        if !asks {
            return Ok(view);
        }
        let kept = self.kept().await?;
        let saved = |ask: &mut SecretAsk| {
            ask.saved_at = kept
                .iter()
                .find(|s| s.reference == ask.reference && s.damaged.is_none())
                .map(|s| s.saved_at);
        };
        view.steps
            .iter_mut()
            .filter_map(|s| s.secret.as_mut())
            .for_each(saved);
        view.secrets.iter_mut().for_each(saved);
        Ok(view)
    }

    /// The operator's yes to a step that asks for a secret stands only once it is saved.
    pub(in crate::run) async fn saved_before_confirm(
        &self,
        run: &str,
        step: Option<&str>,
    ) -> Result<(), Refusal> {
        let Some(step) = step else { return Ok(()) };
        let cell = self.cell(run)?;
        let ask = {
            let run = cell.run.lock().await;
            run.steps
                .iter()
                .position(|s| s.id == step)
                .and_then(|at| run.secret_of(at))
        };
        let Some(ask) = ask else { return Ok(()) };
        if self
            .kept()
            .await?
            .iter()
            .any(|s| s.reference == ask.reference && s.damaged.is_none())
        {
            return Ok(());
        }
        Err(Refusal::new(
            "deploy_secret_missing",
            format!("{} is not saved yet.", ask.name),
            "Type it in the step's field on this computer's page; saving it does the step.",
        ))
    }

    /// The operator typed `value` for `reference` on run `run`'s page (`from`): kept by the source,
    /// and the run told. Only a secret the run asks for is taken.
    pub async fn save_secret(
        &self,
        run: &str,
        reference: &str,
        value: Zeroizing<String>,
        from: &str,
    ) -> Result<RunView, Refusal> {
        let source = self.source_now()?;
        let cell = self.cell(run)?;
        let ask = cell.run.lock().await.asks_for(reference).ok_or_else(|| {
            Refusal::new(
                "deploy_secret_not_asked",
                format!("This run does not ask for {reference} now."),
                "Type a secret in the field the run shows for it.",
            )
        })?;
        let reference = Reference::parse(&ask.reference).map_err(from_vault)?;
        let saved = tokio::task::spawn_blocking(move || source.save(&reference, &value))
            .await
            .map_err(|error| Refusal::new("unavailable", error.to_string(), "Try again."))?
            .map_err(from_vault)?;
        self.change(run, |r| r.secret_saved(&saved.reference, from, now()))
            .await?;
        self.view(run).await
    }

    /// The AI asks the operator for the secret `name` at `folder` (a path in the setup's own place,
    /// for `why`) on run `run`'s page: the field, or, when it is saved already, that it is there.
    pub async fn ask_secret(
        &self,
        run: &str,
        name: &str,
        folder: Option<&str>,
        why: &str,
    ) -> Result<SecretAsk, Refusal> {
        let name = Name::parse(name).map_err(from_vault)?;
        let path = folder.map(Folder::parse).transpose().map_err(from_vault)?;
        let reference = Reference::setup(path.as_ref(), name);
        self.source_now()?;
        let kept = self
            .kept()
            .await?
            .into_iter()
            .find(|s| s.reference == reference.to_string() && s.damaged.is_none());
        let ask = SecretAsk {
            reference: reference.to_string(),
            name: reference.name().to_string(),
            folder: reference.path(),
            prompt: why
                .chars()
                .take(super::super::model::MAX_NOTE_CHARS)
                .collect(),
            input: None,
            saved_at: kept.map(|kept| kept.saved_at),
        };
        if ask.saved_at.is_none() {
            let asked = ask.clone();
            self.change(run, |r| r.ask_secret(asked, now())).await?;
        }
        Ok(ask)
    }
}

/// A desk's source for a test: a local store in a folder of its own, its key in memory.
#[cfg(test)]
pub fn test_secrets(state: &std::path::Path) -> Arc<dyn SecretSource> {
    Arc::new(devagotchi_vault::source::LocalStore::new(
        state,
        Arc::new(devagotchi_vault::key::Memory::default()),
    ))
}
