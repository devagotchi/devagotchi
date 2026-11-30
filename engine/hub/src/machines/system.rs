//! A machine beside its files: its broker's settings (`get_config`, `set_config_value`) and its
//! processes (`list_processes`, `kill_process`), and a web address read from it (`read_url`). The broker on the machine decides what each
//! may do; the hub only names the machine and passes the request on. `machine_inspect` asks
//! the broker itself whether it answers: a machine `online` in `machines` has its link up,
//! which says nothing yet about the broker behind it.

use devagotchi_contracts::{
    BridgeError, BrokerCapabilities, CapabilitiesInput, ConfigGetInput, ConfigRefusal,
    ConfigSetInput, ConfigView, ProcessKillInput, ProcessKilled, ProcessListInput, ProcessPage,
    RequestBody, ResponseBody, UrlContent, UrlReadInput, describe,
};
use rmcp::{
    Json, RoleServer, handler::server::wrapper::Parameters, service::RequestContext, tool,
    tool_router,
};
use schemars::JsonSchema;
use serde::Deserialize;

use crate::mcp::{Hub, unexpected_response};

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MachineInput {
    /// The machine, by its name from `machines`.
    pub machine: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct SetConfigInput {
    /// The machine, by its name from `machines`.
    pub machine: String,
    /// `output_limit_bytes`, `max_operations` or `max_concurrent` (changed here), or
    /// `telemetry_enabled` (0: already off). `workspace`, `allowed_directories`,
    /// `exec_policy`, `allowed_executables`, `blocked_commands`, `default_shell`,
    /// `file_read_line_limit` and `file_write_line_limit` are refused with where they are set
    /// or what to do instead. camelCase (`allowedDirectories`) is read as snake_case.
    pub key: String,
    /// The new value, a whole number.
    pub value: u64,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ListProcessesInput {
    /// The machine, by its name from `machines`.
    pub machine: String,
    /// Only processes whose name or command line contains this (case ignored).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
    /// Most processes to return, 1..=1000 (default 200), busiest first.
    #[serde(default = "devagotchi_contracts::default_process_results")]
    pub max_results: u32,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct KillProcessInput {
    /// The machine, by its name from `machines`.
    pub machine: String,
    /// The process ID, from list_processes.
    pub pid: u32,
    /// Kill at once (SIGKILL) instead of asking it to stop (SIGTERM). On Windows a process is
    /// always ended at once.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub force: bool,
}

#[derive(Debug, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct ReadUrlInput {
    /// The machine, by its name from `machines`.
    pub machine: String,
    /// An http or https address.
    pub url: String,
    /// Where to start in the response body (the previous page's `next_offset`).
    #[serde(default)]
    pub offset: u64,
    /// Bytes to return, 1..=24576 (default 24576).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_bytes: Option<usize>,
}

#[tool_router(router = system_router, vis = "pub(crate)")]
impl Hub {
    #[tool(
        name = "get_config",
        description = describe::GET_CONFIG,
        title = "Read a machine's broker settings",
        annotations(title = "Read a machine's broker settings", read_only_hint = true, open_world_hint = false)
    )]
    async fn get_config(
        &self,
        Parameters(input): Parameters<MachineInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<ConfigView>, Json<BridgeError>> {
        let body = RequestBody::ConfigGet(ConfigGetInput {});
        match self
            .call("get_config", &input.machine, body, context)
            .await?
        {
            ResponseBody::Config(view) => Ok(Json(view)),
            other => Err(unexpected_response("config", &other)),
        }
    }

    #[tool(
        name = "machine_inspect",
        description = describe::INSPECT,
        title = "Check a machine's broker",
        annotations(title = "Check a machine's broker", read_only_hint = true, open_world_hint = false)
    )]
    async fn machine_inspect(
        &self,
        Parameters(input): Parameters<MachineInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<BrokerCapabilities>, Json<BridgeError>> {
        let body = RequestBody::BrokerCapabilities(CapabilitiesInput {});
        match self
            .call("machine_inspect", &input.machine, body, context)
            .await?
        {
            ResponseBody::Capabilities(capabilities) => Ok(Json(capabilities)),
            other => Err(unexpected_response("capabilities", &other)),
        }
    }

    #[tool(
        name = "set_config_value",
        description = describe::SET_CONFIG_VALUE,
        title = "Change a machine's broker limit",
        annotations(title = "Change a machine's broker limit", read_only_hint = false, destructive_hint = true, idempotent_hint = true, open_world_hint = false)
    )]
    async fn set_config_value(
        &self,
        Parameters(input): Parameters<SetConfigInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<ConfigView>, Json<ConfigRefusal>> {
        let refused = |Json(error): Json<BridgeError>| Json(ConfigRefusal::of(error, &input.key));
        let body = RequestBody::ConfigSet(ConfigSetInput {
            key: input.key.clone(),
            value: input.value,
        });
        match self
            .call("set_config_value", &input.machine, body, context)
            .await
        {
            Ok(ResponseBody::Config(view)) => Ok(Json(view)),
            Ok(other) => Err(refused(unexpected_response("config", &other))),
            Err(error) => Err(refused(error)),
        }
    }

    #[tool(
        name = "list_processes",
        description = describe::LIST_PROCESSES,
        title = "List a machine's processes",
        annotations(title = "List a machine's processes", read_only_hint = true, open_world_hint = false)
    )]
    async fn list_processes(
        &self,
        Parameters(input): Parameters<ListProcessesInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<ProcessPage>, Json<BridgeError>> {
        let body = RequestBody::ProcessList(ProcessListInput {
            filter: input.filter,
            max_results: input.max_results,
        });
        match self
            .call("list_processes", &input.machine, body, context)
            .await?
        {
            ResponseBody::Processes(page) => Ok(Json(page)),
            other => Err(unexpected_response("processes", &other)),
        }
    }

    #[tool(
        name = "kill_process",
        description = describe::KILL_PROCESS,
        title = "Stop a process on a machine",
        annotations(title = "Stop a process on a machine", read_only_hint = false, destructive_hint = true, idempotent_hint = false, open_world_hint = false)
    )]
    async fn kill_process(
        &self,
        Parameters(input): Parameters<KillProcessInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<ProcessKilled>, Json<BridgeError>> {
        let body = RequestBody::ProcessKill(ProcessKillInput {
            pid: input.pid,
            force: input.force,
        });
        match self
            .call("kill_process", &input.machine, body, context)
            .await?
        {
            ResponseBody::Killed(killed) => Ok(Json(killed)),
            other => Err(unexpected_response("killed", &other)),
        }
    }

    #[tool(
        name = "read_url",
        description = describe::READ_URL,
        title = "Read a web address from a machine",
        annotations(title = "Read a web address from a machine", read_only_hint = true, open_world_hint = true)
    )]
    async fn read_url(
        &self,
        Parameters(input): Parameters<ReadUrlInput>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<UrlContent>, Json<BridgeError>> {
        let body = RequestBody::UrlRead(UrlReadInput {
            url: input.url,
            offset: input.offset,
            max_bytes: input.max_bytes,
        });
        match self.call("read_url", &input.machine, body, context).await? {
            ResponseBody::Url(content) => Ok(Json(content)),
            other => Err(unexpected_response("url", &other)),
        }
    }
}
