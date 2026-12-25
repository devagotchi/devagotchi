//! Workflows with direct links (increment 68): the AI does the work, its person just clicks.
//!
//! An AI asked to "connect my server" starts a workflow (`workflow_start`, `mcp.rs`) and
//! hands its person one link, `<hub>/go/<token>` (`web/`). The link is the
//! credential, as the line `machine_add` hands an AI already is: nobody signs in to follow
//! it. The page walks them through the workflow's steps and ticks each the moment the hub
//! sees it done, while the AI follows along with `workflow_wait` and carries on.
//!
//! - **Workflows are content, steps are code.** The site's `content/workflows.json` says
//!   which workflows there are and their words (`site/workflows.rs`); each step names a kind
//!   this module runs: `machine` (done when a machine enrolled through this workflow is
//!   online), `phone` (done when the account has a push subscription), `secure_account`
//!   (done when the account is secured; optional, it never holds a workflow up) and `done`
//!   (the closing step). A workflow keeps the definition it started with, so a site changed
//!   later never reshapes one under way.
//! - **Steps are seen, not claimed.** Whoever looks (the AI's tools, the page, its poll) gets
//!   the hub's own view: the machine's link, the account's phones, the account itself. A step
//!   seen done is recorded once, on the tenant's chain, and stays done; when every step that
//!   is not optional is, the workflow completes and its link stops granting anything.
//! - **A step the hub cannot do says why** (`unavailable`): a hub that hands out no builds
//!   (or none for that OS) has no one-line install, one that sends no notifications has no
//!   phone step, a tenant waiting to be let in or at its plan's machine limit adds no
//!   machine. Nobody is handed a command that cannot work.
//!
//! # Owns
//!
//! `tenancy_workflows`: each workflow under way, its steps and its link's hash.
//!
//! # Serves
//!
//! The MCP tools `workflow_start`, `workflow_status`, `workflow_wait`, `workflow_list` and
//! `workflow_cancel` (`mcp.rs`), and the link's page, `/go/<token>` (`web`).
//!
//! # Settings
//!
//! - The workflows and their words: the site's `content/workflows.json`.
//! - `workflows.link_ttl_secs` in the hub's config (deploy-time): how long a link works.
//!
//! # Depends on
//!
//! `crate::machines` (a machine enrolled and online), `crate::clients::notify` (a phone's push),
//! `crate::identity` (the account), `crate::site` (the workflows' content), `crate::ops`
//! (the funnel).

pub(crate) mod mcp;
mod status;
pub mod stored;
pub(crate) mod web;

mod service;

pub(crate) use service::MachineSeen;
pub use service::Workflows;
pub use status::{StepStatus, WorkflowStatus};

#[cfg(test)]
mod tests;
