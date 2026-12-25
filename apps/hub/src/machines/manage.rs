//! Machine enrollment, updates and listing through the hub.
use devagotchi_contracts::BridgeError;
use rmcp::{
    Json, RoleServer, handler::server::wrapper::Parameters, service::RequestContext, tool,
    tool_router,
};

use crate::clients::mcp::{
    Hub, join_line,
    schema::{MachineAdd, MachineAdded, MachineUpdate, MachineUpdated, Machines},
};
use crate::machines::join::http::add_line;

impl Hub {
    /// Add `name` (already trimmed and lowercased) as one of `subject`'s machines: its lines
    /// and code. What `machine_add` answers an AI and the add-a-machine screen
    /// (`machines::http`) shows its person: one action, so each caller records it as the same
    /// line, the tool's name with the machine's name as its target.
    pub(crate) async fn machine_added(
        &self,
        subject: &crate::identity::Subject,
        name: &str,
    ) -> devagotchi_contracts::BridgeResult<MachineAdded> {
        let (device, code) = self.add_own_machine(subject, name).await?;
        let hub = self.config.public_url.trim_end_matches('/');
        // A hub with its own accounts approves a machine in the browser (`/add`, no secret in
        // the line); without them, the line carries the code.
        let approved = self.config.has_accounts();
        let line = |os: &str| {
            if approved {
                add_line(hub, os, name)
            } else {
                join_line(hub, os, &code)
            }
        };
        Ok(MachineAdded {
            name: name.to_string(),
            code: code.clone(),
            expires_at: crate::engine::system::now_secs() + crate::machines::devices::CODE_TTL_SECS,
            linux: line("linux"),
            windows: line("windows"),
            approve: approved.then(|| format!("{hub}/device")),
            server: Some(join_line(hub, "server", &code)),
            docker: join_line(hub, "docker", &code),
            host: join_line(hub, "host", &code),
            manual: format!(
                "Download the archive and SHA256SUMS from {hub}/dist/ for this machine, check the sum, unpack, then: printf '%s\\n' '{code}' | devagotchi link enroll --state-dir ~/.local/state/devagotchi-link --hub {hub} --device {device} --broker <broker-endpoint>"
            ),
        })
    }
}

#[tool_router(router = manage_router, vis = "pub(crate)")]
impl Hub {
    #[tool(
        name = "machine_add",
        description = "Add one of the user's own machines to this account. Returns a line per OS: linux and windows install for the user who runs them, then show a code the user approves at approve, signed in here. Also a one-time code for Docker Compose, Proxmox or Incus, a tarball and a server line (sudo), which join with the code alone. If you can run commands on this computer, run its line yourself.",
        title = "Add a machine",
        annotations(
            title = "Add a machine",
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = false
        )
    )]
    async fn machine_add(
        &self,
        Parameters(input): Parameters<MachineAdd>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<MachineAdded>, Json<BridgeError>> {
        let subject = self.subject(&context)?;
        let name = input.name.trim().to_ascii_lowercase();
        let result = self.machine_added(&subject, &name).await;
        self.recorded(&subject, "machine_add", "", &name, result)
            .await
    }

    #[tool(
        name = "machine_update",
        description = "Update one of the user's machines to the hub's current build now. Waits for its running jobs to finish unless force is true; the machine is offline for about a minute.",
        title = "Update a machine",
        annotations(
            title = "Update a machine",
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = true,
            open_world_hint = false
        )
    )]
    async fn machine_update(
        &self,
        Parameters(input): Parameters<MachineUpdate>,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<MachineUpdated>, Json<BridgeError>> {
        let subject = self.subject(&context)?;
        let machine = input.machine.clone();
        let result = self
            .update_machine(&subject, input)
            .await
            .map_err(|Json(e)| e);
        self.recorded(&subject, "machine_update", &machine, "", result)
            .await
    }

    #[tool(
        name = "machines",
        description = "Start here for anything on the user's own machines (servers, PCs, devspaces): every machine you can work on here, and its status: online (its broker answered just now), link_up_broker_silent (follow its next), offline (off, asleep or its link stopped: tell the user, do not retry), not_enrolled or revoked. Pass a machine's name as `machine` to the other tools.",
        title = "List my machines",
        annotations(
            title = "List my machines",
            read_only_hint = true,
            open_world_hint = false
        )
    )]
    async fn machines(
        &self,
        context: RequestContext<RoleServer>,
    ) -> Result<Json<Machines>, Json<BridgeError>> {
        let subject = self.subject(&context)?;
        let result = Ok(Machines {
            machines: self.machine_status(&subject).await,
        });
        self.recorded(&subject, "machines", "", "", result).await
    }
}
