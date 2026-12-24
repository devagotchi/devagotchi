//! A deployment run on this computer (`devagotchi_deploy`), driven through `devagotchi mcp --deploy`'s
//! tools (`tools.rs`, on [`DeployAdapter`]): the runs of this AI session, the page the operator watches them on,
//! and each step's commands run as jobs of this user's broker, their output followed into the run
//! as it is written. The commands are the plan's (`devagotchi_deploy::plan::command`); nothing an AI
//! types is run here, and the adapter still makes no request of its own: the page only listens, on
//! 127.0.0.1. A secret is named by its Vaultix-shaped reference and reached only through
//! `devagotchi_vault::source` (`secrets.rs`): typed on the page, used by ssh's askpass (this
//! binary), never in an answer.

mod adapter;
mod execute;
pub mod secrets;
#[cfg(test)]
mod tests;
mod tools;

use std::{
    path::{Path, PathBuf},
    sync::Arc,
};

use devagotchi_deploy::{
    plan::{Plan, PlanError, links::ProviderCatalog},
    run::{
        desk::{Desk, now},
        model::{Driver, Refusal},
    },
    view::{self, page::Page},
};

pub use adapter::{DeployAdapter, INSTRUCTIONS};
pub use execute::{BrokerRunner, execute};
pub use tools::{APP_ONLY, VIEWED};

/// The plan a test or a demo follows instead of the built-in one: a file's path. Read once, where
/// `devagotchi mcp` starts; every run says where its plan came from.
pub const PLAN_ENV: &str = "DEVAGOTCHI_DEPLOY_PLAN";

/// An SSH configuration file every deploy command reads instead of the user's own: for a test's
/// keys and known hosts. Read once, where `devagotchi mcp --deploy` starts.
pub const SSH_CONFIG_ENV: &str = "DEVAGOTCHI_DEPLOY_SSH_CONFIG";

/// The deploy runs of this session, and their page once it is opened.
pub struct Deploy {
    pub desk: Arc<Desk>,
    page: tokio::sync::OnceCell<Page>,
}

impl Deploy {
    /// The runs kept under `state`, following the plan in `plan_file` when one is named, else the
    /// plan this build carries.
    pub fn new(state: &Path, plan_file: Option<PathBuf>) -> Self {
        let (plan, source) = match plan_file {
            Some(path) => (
                std::fs::read_to_string(&path)
                    .map_err(|error| PlanError(format!("{}: {error}", path.display())))
                    .and_then(|text| Plan::read(&text)),
                format!("{} ({PLAN_ENV})", path.display()),
            ),
            None => (Plan::built_in(), "the plan this build carries".to_string()),
        };
        Self {
            desk: Arc::new(Desk::new(state, plan, &source, Arc::new(ProviderCatalog))),
            page: tokio::sync::OnceCell::new(),
        }
    }

    /// The page, opened on its first use.
    pub async fn page(&self) -> Result<&Page, Refusal> {
        self.page
            .get_or_try_init(|| Page::open(self.desk.clone()))
            .await
            .map_err(|error| {
                Refusal::new(
                    "unavailable",
                    format!("The page could not listen on 127.0.0.1: {error}"),
                    "Try again; the run itself goes on without it.",
                )
            })
    }
}

/// Whether the client renders MCP Apps views: it declared the extension in `initialize`, or (MCP
/// 2026-07-28) in this request's `_meta` client capabilities.
pub fn renders_views(
    info: Option<&rmcp::model::ClientConfig>,
    meta: Option<&rmcp::model::RequestMetaObject>,
) -> bool {
    let declared = info
        .and_then(|info| info.capabilities.extensions.as_ref())
        .is_some_and(|extensions| extensions.contains_key(view::EXTENSION));
    let per_request = meta
        .and_then(|meta| meta.get("io.modelcontextprotocol/clientCapabilities"))
        .and_then(|capabilities| capabilities.get("extensions"))
        .and_then(|extensions| extensions.get(view::EXTENSION))
        .is_some();
    declared || per_request
}

/// The AI driving a run, as its session reported it in `initialize`, with the model as it states.
pub fn driver(
    info: Option<&rmcp::model::ClientConfig>,
    model: Option<String>,
    renders_views: bool,
) -> Driver {
    let client = info.map(|info| &info.client_info);
    Driver {
        client: client.map_or_else(
            || "an MCP client that gave no name".to_string(),
            |c| c.name.clone(),
        ),
        client_title: client.and_then(|c| c.title.clone()),
        client_version: client.map_or_else(String::new, |c| c.version.clone()),
        model: model
            .map(|model| model.trim().chars().take(80).collect::<String>())
            .filter(|model| !model.is_empty()),
        renders_views,
        seen_at: now(),
    }
}

/// A refusal as a tool's error: its code, and its message with what to do next.
pub fn refused(refusal: Refusal) -> devagotchi_contracts::BridgeError {
    devagotchi_contracts::BridgeError::new(
        &refusal.code,
        format!("{} Next: {}", refusal.message, refusal.next),
    )
}

/// `devagotchi mcp --deploy`: serve the deploy tools on this process's stdio against the broker at
/// `socket`, keeping runs under `state`. The plan is the built-in one unless [`PLAN_ENV`] names a
/// file (tests and demos).
pub fn serve_blocking(socket: PathBuf, state: PathBuf) -> devagotchi_contracts::BridgeResult<()> {
    use devagotchi_contracts::BridgeError;
    use rmcp::{ServiceExt, transport::stdio};

    let plan = std::env::var_os(PLAN_ENV)
        .filter(|value| !value.is_empty())
        .map(PathBuf::from);
    if let Some(config) = std::env::var(SSH_CONFIG_ENV).ok().filter(|v| !v.is_empty()) {
        devagotchi_deploy::plan::command::use_ssh_config(config);
    }
    // This binary is ssh's askpass for a saved password, and what the plan's `devagotchi` runs.
    let helper = std::env::current_exe().map_err(|error| {
        BridgeError::new(
            "mcp_start_failed",
            format!("cannot find this binary: {error}"),
        )
    })?;
    devagotchi_deploy::plan::login::use_helper(helper.display().to_string());
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .map_err(|error| BridgeError::new("mcp_runtime", error.to_string()))?;
    runtime.block_on(async move {
        let deploy = Arc::new(Deploy::new(&state, plan));
        // Where a secret is kept and read, by reference: the one seam (the local store on this
        // computer until the person has Vaultix).
        deploy
            .desk
            .keep_secrets_in(devagotchi_vault::source::this_computer(&state));
        let service = DeployAdapter::new(socket, deploy)
            .serve(stdio())
            .await
            .map_err(|error| BridgeError::new("mcp_start_failed", error.to_string()))?;
        service
            .waiting()
            .await
            .map_err(|error| BridgeError::new("mcp_service_failed", error.to_string()))?;
        Ok(())
    })
}
