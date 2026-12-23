//! The deploy run's tools: the plan, a run started with its live view, its next step run through
//! this user's broker, a step reported, a wait for the operator, the finish. Two more are the
//! view's own (`deploy_run_watch`, `deploy_operator_act`), listed only to a client that renders
//! views and hidden from its model there (MCP Apps, `visibility: ["app"]`).

use std::{sync::Arc, time::Duration};

use devagotchi_contracts::{BridgeError, describe};
use devagotchi_deploy::run::{
    Begun,
    desk::now,
    inputs::{
        ActInput, FinishInput, PlanGetInput, RunInput, RunStartInput, StepReportInput,
        StepRunInput, WaitInput,
    },
    model::{
        ACT_TOOL, GET_TOOL, MAX_WAIT_S, PlanView, RunView, Started, TELL_THE_OPERATOR, ViewLink,
        WATCH_TOOL,
    },
};
use rmcp::{
    Json, RoleServer, handler::server::wrapper::Parameters, service::RequestContext, tool,
    tool_router,
};

use super::{Deploy, DeployAdapter, refused};
use crate::deploy;

/// The tools only the view calls.
pub const APP_ONLY: [&str; 2] = [WATCH_TOOL, ACT_TOOL];
/// The tools whose answer the view draws.
pub const VIEWED: [&str; 3] = ["deploy_run_start", GET_TOOL, "deploy_view_link"];

fn waited(seconds: u64) -> Result<Duration, Json<BridgeError>> {
    if (1..=MAX_WAIT_S).contains(&seconds) {
        Ok(Duration::from_secs(seconds))
    } else {
        Err(Json(BridgeError::new(
            "invalid_arguments",
            format!("wait_seconds must be 1 to {MAX_WAIT_S}"),
        )))
    }
}

impl DeployAdapter {
    fn deploy(&self) -> Result<&Arc<Deploy>, Json<BridgeError>> {
        Ok(&self.deploy)
    }

    /// The AI called a deploy tool on `run`: the view shows when.
    async fn seen(&self, run: &str) -> Result<(), Json<BridgeError>> {
        let deploy = self.deploy()?;
        deploy
            .desk
            .change(run, |r| r.seen(now()))
            .await
            .map_err(|e| Json(refused(e)))
    }

    /// Whether this caller's client renders views.
    fn renders(context: &RequestContext<RoleServer>) -> bool {
        let info = context.peer.peer_info();
        deploy::renders_views(info.as_deref(), Some(&context.meta))
    }
}

#[tool_router(router = tool_router, vis = "pub(super)")]
impl DeployAdapter {
    #[tool(
        name = "deploy_plan_get",
        description = describe::DEPLOY_PLAN_GET,
        title = "Read the setup plan",
        annotations(title = "Read the setup plan", read_only_hint = true, open_world_hint = false)
    )]
    async fn deploy_plan_get(
        &self,
        Parameters(_): Parameters<PlanGetInput>,
    ) -> Result<Json<PlanView>, Json<BridgeError>> {
        let deploy = self.deploy()?;
        let plan = deploy.desk.plan().map_err(|e| Json(refused(e)))?;
        Ok(Json(PlanView::of(plan, deploy.desk.source())))
    }

    #[tool(
        name = "deploy_run_start",
        description = describe::DEPLOY_RUN_START,
        title = "Start setting up a server",
        annotations(
            title = "Start setting up a server",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn deploy_run_start(
        &self,
        Parameters(input): Parameters<RunStartInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<Started>, Json<BridgeError>> {
        let deploy = self.deploy()?;
        let info = context.peer.peer_info();
        let driver = deploy::driver(info.as_deref(), input.model, Self::renders(&context));
        let run = deploy
            .desk
            .start(driver)
            .await
            .map_err(|e| Json(refused(e)))?;
        let page = deploy.page().await.map_err(|e| Json(refused(e)))?;
        let view_url = page.link(&run.run).map_err(|e| Json(refused(e)))?;
        Ok(Json(Started {
            view_url,
            tell_the_operator: TELL_THE_OPERATOR.to_string(),
            run,
        }))
    }

    #[tool(
        name = "deploy_run_get",
        description = describe::DEPLOY_RUN_GET,
        title = "Read a deploy run",
        annotations(title = "Read a deploy run", read_only_hint = true, open_world_hint = false)
    )]
    async fn deploy_run_get(
        &self,
        Parameters(input): Parameters<RunInput>,
    ) -> Result<Json<RunView>, Json<BridgeError>> {
        self.seen(&input.run).await?;
        let view = self.deploy()?.desk.view(&input.run).await;
        view.map(Json).map_err(|e| Json(refused(e)))
    }

    #[tool(
        name = "deploy_view_link",
        description = describe::DEPLOY_VIEW_LINK,
        title = "Get a new link to the run's page",
        annotations(title = "Get a new link to the run's page", read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = false)
    )]
    async fn deploy_view_link(
        &self,
        Parameters(input): Parameters<RunInput>,
    ) -> Result<Json<ViewLink>, Json<BridgeError>> {
        self.seen(&input.run).await?;
        let page = self.deploy()?.page().await.map_err(|e| Json(refused(e)))?;
        let view_url = page.link(&input.run).map_err(|e| Json(refused(e)))?;
        Ok(Json(ViewLink {
            run: input.run.clone(),
            view_url,
            tell_the_operator: TELL_THE_OPERATOR.to_string(),
        }))
    }

    #[tool(
        name = "deploy_step_run",
        description = describe::DEPLOY_STEP_RUN,
        title = "Run the next setup step",
        annotations(
            title = "Run the next setup step",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    async fn deploy_step_run(
        &self,
        Parameters(input): Parameters<StepRunInput>,
    ) -> Result<Json<RunView>, Json<BridgeError>> {
        let wait = waited(input.wait_seconds)?;
        self.seen(&input.run).await?;
        let deploy = self.deploy()?.clone();
        let desk = deploy.desk.clone();
        let begun = desk
            .change(&input.run, |r| {
                r.begin(&input.step, now(), &|attempt, folder| {
                    desk.upload_dir(&input.run, attempt, folder)
                })
            })
            .await
            .map_err(|e| Json(refused(e)))?
            .map_err(|e| Json(refused(e)))?;
        if let Begun::Commands(commands) = begun {
            let view = desk.view(&input.run).await.map_err(|e| Json(refused(e)))?;
            let step = view.steps.iter().find(|s| s.id == input.step);
            let plan_step = desk
                .plan()
                .ok()
                .and_then(|plan| plan.step(&input.step).cloned());
            let upload = match (plan_step.and_then(|s| s.upload), step) {
                (Some(folder), Some(step)) => Some(deploy::Upload {
                    parent: desk.upload_parent(&input.run, step.attempt),
                    folder,
                }),
                _ => None,
            };
            tokio::spawn(deploy::execute(
                desk.clone(),
                self.socket.clone(),
                self.caller.clone(),
                input.run.clone(),
                input.step.clone(),
                commands,
                upload,
            ));
        }
        let view = desk.wait(&input.run, None, wait, false).await;
        view.map(Json).map_err(|e| Json(refused(e)))
    }

    #[tool(
        name = "deploy_step_report",
        description = describe::DEPLOY_STEP_REPORT,
        title = "Report a setup step",
        annotations(title = "Report a setup step", read_only_hint = false, destructive_hint = false, idempotent_hint = false, open_world_hint = false)
    )]
    async fn deploy_step_report(
        &self,
        Parameters(input): Parameters<StepReportInput>,
    ) -> Result<Json<RunView>, Json<BridgeError>> {
        self.seen(&input.run).await?;
        let desk = self.deploy()?.desk.clone();
        desk.change(&input.run, |r| r.report(&input, now()))
            .await
            .map_err(|e| Json(refused(e)))?
            .map_err(|e| Json(refused(e)))?;
        desk.view(&input.run)
            .await
            .map(Json)
            .map_err(|e| Json(refused(e)))
    }

    #[tool(
        name = "deploy_run_wait",
        description = describe::DEPLOY_RUN_WAIT,
        title = "Wait for the operator",
        annotations(title = "Wait for the operator", read_only_hint = true, open_world_hint = false)
    )]
    async fn deploy_run_wait(
        &self,
        Parameters(input): Parameters<WaitInput>,
    ) -> Result<Json<RunView>, Json<BridgeError>> {
        let wait = waited(input.wait_seconds)?;
        self.seen(&input.run).await?;
        let view = self
            .deploy()?
            .desk
            .wait(&input.run, None, wait, false)
            .await;
        view.map(Json).map_err(|e| Json(refused(e)))
    }

    #[tool(
        name = "deploy_run_finish",
        description = describe::DEPLOY_RUN_FINISH,
        title = "Finish the setup",
        annotations(title = "Finish the setup", read_only_hint = false, destructive_hint = false, idempotent_hint = true, open_world_hint = false)
    )]
    async fn deploy_run_finish(
        &self,
        Parameters(input): Parameters<FinishInput>,
    ) -> Result<Json<RunView>, Json<BridgeError>> {
        self.seen(&input.run).await?;
        let desk = self.deploy()?.desk.clone();
        desk.change(&input.run, |r| r.finish(&input.note, now()))
            .await
            .map_err(|e| Json(refused(e)))?
            .map_err(|e| Json(refused(e)))?;
        desk.view(&input.run)
            .await
            .map(Json)
            .map_err(|e| Json(refused(e)))
    }

    #[tool(
        name = "deploy_run_watch",
        description = describe::DEPLOY_RUN_WATCH,
        title = "Follow a deploy run",
        annotations(title = "Follow a deploy run", read_only_hint = true, open_world_hint = false)
    )]
    async fn deploy_run_watch(
        &self,
        Parameters(input): Parameters<WaitInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<RunView>, Json<BridgeError>> {
        if !Self::renders(&context) {
            return Err(Json(view_only()));
        }
        let wait = waited(input.wait_seconds)?;
        let view = self
            .deploy()?
            .desk
            .wait(&input.run, input.after, wait, true)
            .await;
        view.map(Json).map_err(|e| Json(refused(e)))
    }

    #[tool(
        name = "deploy_operator_act",
        description = describe::DEPLOY_OPERATOR_ACT,
        title = "Act on a deploy run",
        annotations(title = "Act on a deploy run", read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = false)
    )]
    async fn deploy_operator_act(
        &self,
        Parameters(input): Parameters<ActInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<RunView>, Json<BridgeError>> {
        if !Self::renders(&context) {
            return Err(Json(view_only()));
        }
        let info = context.peer.peer_info();
        let client = info
            .as_deref()
            .map(|info| {
                info.client_info
                    .title
                    .clone()
                    .unwrap_or_else(|| info.client_info.name.clone())
            })
            .unwrap_or_else(|| "the chat".to_string());
        let from = format!("in {client}'s view");
        let desk = self.deploy()?.desk.clone();
        desk.change(&input.run, |r| {
            r.act(input.action, input.step.as_deref(), &from, now())
        })
        .await
        .map_err(|e| Json(refused(e)))?
        .map_err(|e| Json(refused(e)))?;
        desk.view(&input.run)
            .await
            .map(Json)
            .map_err(|e| Json(refused(e)))
    }
}

/// A view's tool called by a client that renders no view: its model could be pressing the
/// operator's buttons, so it is refused.
pub fn view_only() -> BridgeError {
    BridgeError::new(
        "deploy_view_only",
        "This tool is the deploy view's own, for a client that draws it. Next: the operator acts on the run's page (deploy_view_link).",
    )
}
