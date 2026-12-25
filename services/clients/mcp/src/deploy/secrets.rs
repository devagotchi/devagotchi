//! The secrets' tools in `devagotchi mcp --deploy` (POA&M 324): the secrets kept for the setup on
//! this computer, by reference, and a secret asked for by name, typed by the operator on the run's
//! page. Both go through the one seam (`devagotchi_vault::source`). Neither tool takes a value or
//! answers one: the value goes from the operator's keyboard to where it is kept, and from there
//! into ssh's askpass, and nowhere else.

use std::sync::Arc;

use devagotchi_contracts::{BridgeError, describe};
use devagotchi_deploy::{
    run::inputs::{SecretAskInput, SecretListInput},
    secret::{ALREADY_SAVED, SecretAsked, SecretKept, SecretList, TELL_THE_OPERATOR},
};
use rmcp::{Json, handler::server::wrapper::Parameters, tool, tool_router};

use super::{Deploy, DeployAdapter, refused};

fn no_vault() -> BridgeError {
    BridgeError::new(
        "deploy_no_vault",
        "This session has nowhere to keep a secret. Next: the operator saves it in a terminal here: devagotchi secret set NAME --for PATH.",
    )
}

/// `deploy_secret_list`'s answer: names, folders and times, and where the key is.
pub async fn listed(deploy: &Deploy) -> Result<SecretList, BridgeError> {
    let source = deploy.desk.secrets().cloned().ok_or_else(no_vault)?;
    let (kept, place) = tokio::task::spawn_blocking(move || {
        Ok::<_, devagotchi_vault::refusal::VaultError>((source.list()?, source.place()?))
    })
    .await
    .map_err(|error| BridgeError::new("unavailable", error.to_string()))?
    .map_err(|error| BridgeError::new(error.code, error.message))?;
    Ok(SecretList {
        key: place.key_words(),
        vault: place.dir,
        secrets: kept
            .into_iter()
            .map(|s| SecretKept {
                reference: s.reference,
                name: s.name,
                folder: s.folder,
                saved_at: s.saved_at,
                damaged: s.damaged,
            })
            .collect(),
    })
}

/// `deploy_secret_ask`'s answer: the field on the run's page and its link, or that it is saved.
pub async fn asked(deploy: &Deploy, input: SecretAskInput) -> Result<SecretAsked, BridgeError> {
    let ask = deploy
        .desk
        .ask_secret(&input.run, &input.name, input.folder.as_deref(), &input.why)
        .await
        .map_err(refused)?;
    let saved = ask.saved_at.is_some();
    let view_url = if saved {
        None
    } else {
        let page = deploy.page().await.map_err(refused)?;
        Some(page.link(&input.run).map_err(refused)?)
    };
    Ok(SecretAsked {
        run: input.run,
        reference: ask.reference,
        name: ask.name,
        folder: ask.folder,
        saved,
        saved_at: ask.saved_at,
        view_url,
        tell_the_operator: if saved {
            ALREADY_SAVED
        } else {
            TELL_THE_OPERATOR
        }
        .to_string(),
    })
}

#[tool_router(router = secret_router, vis = "pub(super)")]
impl DeployAdapter {
    #[tool(
        name = "deploy_secret_list",
        description = describe::DEPLOY_SECRET_LIST,
        title = "List the vault's secrets",
        annotations(title = "List the vault's secrets", read_only_hint = true, open_world_hint = false)
    )]
    async fn deploy_secret_list(
        &self,
        Parameters(_): Parameters<SecretListInput>,
    ) -> Result<Json<SecretList>, Json<BridgeError>> {
        listed(&self.deploy).await.map(Json).map_err(Json)
    }

    #[tool(
        name = "deploy_secret_ask",
        description = describe::DEPLOY_SECRET_ASK,
        title = "Ask for a secret",
        annotations(
            title = "Ask for a secret",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn deploy_secret_ask(
        &self,
        Parameters(input): Parameters<SecretAskInput>,
    ) -> Result<Json<SecretAsked>, Json<BridgeError>> {
        let deploy: &Arc<Deploy> = &self.deploy;
        deploy
            .desk
            .change(&input.run, |r| r.seen(devagotchi_deploy::run::desk::now()))
            .await
            .map_err(|e| Json(refused(e)))?;
        asked(deploy, input).await.map(Json).map_err(Json)
    }
}
