//! The hub's modules, gathered once ([`CORE`]), and what each part of the hub reads from them:
//! the typed API's list, the router, the flags, the actions a person finishes, the vault's
//! inventory, and the page staff see them on.

use axum::Router;
use devagotchi_contracts::BridgeResult;

use super::model::{Api, Condition, Health, Module, ModuleView, ScreenView};
use crate::AppState;
use crate::agenticff::input::service::Action;
use crate::commercial::extensions::HubHandle;
use crate::engine::database::model::Sealed;
use crate::identity::accounts::Accounts;
use crate::ops::flags::model::Flag;

/// The hub's own modules. This list is the one place outside a module that names it to plug it
/// in; a capability joins it when its folder is a module (POA&M 331).
pub const CORE: &[&Module] = &[&crate::connections::MODULE];

/// Each module's endpoints, by the generated client file they go to.
pub fn api() -> impl Iterator<Item = Api> {
    CORE.iter().flat_map(|module| module.api.iter().copied())
}

/// Every module's routes.
pub(crate) fn routes() -> Router<AppState> {
    CORE.iter()
        .filter_map(|module| module.routes)
        .fold(Router::new(), |router, routes| router.merge(routes()))
}

/// Each module's switch.
pub fn switches() -> impl Iterator<Item = &'static Flag> {
    CORE.iter().filter_map(|module| module.switch)
}

/// Every action a module asks a person to finish.
pub(crate) fn asks() -> impl Iterator<Item = &'static Action> {
    CORE.iter().flat_map(|module| module.asks.iter())
}

/// The secrets every module keeps sealed for the service itself.
pub(crate) async fn vault(accounts: &Accounts) -> BridgeResult<Vec<Sealed>> {
    let mut secrets = Vec::new();
    for read in CORE.iter().filter_map(|module| module.vault) {
        secrets.extend(read(accounts).await?);
    }
    Ok(secrets)
}

/// Every module on this hub, its edition's after its own, as staff read them.
pub(crate) async fn views(state: &AppState) -> Vec<ModuleView> {
    let handle = HubHandle::new(state.clone());
    let edition = state.hub.config.extensions.modules.iter();
    let all = CORE
        .iter()
        .map(|module| (*module, false))
        .chain(edition.map(|module| (*module, true)));
    let mut views = Vec::new();
    for (module, edition) in all {
        views.push(view(state, &handle, module, edition).await);
    }
    views
}

async fn view(
    state: &AppState,
    handle: &HubHandle,
    module: &'static Module,
    edition: bool,
) -> ModuleView {
    let flags = state.hub.config.flags();
    let hub = crate::ops::flags::http::context(state, None);
    let rules = module
        .switch
        .and_then(|flag| flags.stored(flag.key))
        .map(|stored| stored.rules)
        .unwrap_or_default();
    ModuleView {
        key: module.key.to_string(),
        title: module.title.to_string(),
        holds: module.holds.to_string(),
        edition,
        on: module.switch.is_none_or(|flag| flags.on(flag.key, &hub)),
        switch: module.switch.map(|flag| flag.key.to_string()),
        custom_rules: rules.len() > 1 || rules.iter().any(|rule| !rule.when.is_empty()),
        health: match module.check {
            Some(check) => check(handle).await,
            None => Health::of(Condition::NotChecked, ""),
        },
        screens: module
            .screens
            .iter()
            .map(|screen| ScreenView {
                audience: screen.audience,
                title: screen.title.to_string(),
                path: screen.path.to_string(),
            })
            .collect(),
        endpoints: module
            .api
            .iter()
            .flat_map(|(_, endpoints)| endpoints.iter())
            .map(|endpoint| endpoint.name.to_string())
            .collect(),
        tools: module.tools.iter().map(ToString::to_string).collect(),
        tables: module.tables.iter().map(ToString::to_string).collect(),
    }
}
