//! Moving a guest account into a real one (`connect-scopes-and-guest-merge.md` §B): what a
//! guest holds, read in one transaction for the preview, and the move, in one transaction of
//! its own that reads it again and asks the caller's decision before it writes. Who may move
//! and what each clash becomes are decided in `identity::service`; this is the SQL.
//!
//! What moves, table by table:
//! - AI connections: every `oauth_tokens` row of the guest's, re-keyed to the account and its
//!   tenant with the same family, client, scope, resource, expiry and family end, so the next
//!   refresh issues the account's tokens. Codes not yet exchanged end; the families that
//!   called (`tenancy_clients`) join the account's tenant's.
//! - Machines: `machine_devices.owner` and the unused `machine_enroll_codes` (hub-wide) name
//!   the account. A machine's stored name stays: the machine itself uses it on the link. The
//!   guest browser's push subscriptions follow.
//! - Boards: copied into the account's tenant under the account, history and all, and the
//!   guest's retired (`boards`): board history is append-only, so it is never moved or deleted.
//! - Offers: the guest's tenant's yes moves when the account's tenant has none.
//! - The guest: `merged_into` names the account, it is disabled, its sign-in sessions end, and
//!   both tenants' chains record `account.merged` with the counts.
//!
//! Left with the closed guest, in its own tenant: its chain, settings, catalogs, machine access
//! records, API keys and registered agents.

mod boards;
mod service;
mod store;

#[cfg(test)]
pub(crate) use boards::{BOARD_TABLES, WORKFLOW_TABLES};
pub(crate) use service::{plan, preview};

use super::Account;
use crate::identity::model::{ChainRecord, MoveCounts};

/// One machine the guest holds: the name it is stored under, and the name the guest knew.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldMachine {
    pub stored: String,
    pub shown: String,
}

/// One board the guest holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HeldBoard {
    pub id: String,
    pub name: String,
}

/// What a guest holds, and what the account it would move into already has.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Holdings {
    pub guest: Account,
    pub into: Account,
    /// The guest's tenant is not the guest's alone: another account is in it, it is an
    /// organisation, or the guest is a member of an organisation outside the account's tenant.
    pub shared: bool,
    /// The guest went unused past its idle time and has ended.
    pub lapsed: bool,
    pub machines: Vec<HeldMachine>,
    /// The account's machines, by the names it knows them.
    pub into_machines: Vec<String>,
    /// The guest's connected AI apps: one per token family with a live refresh token, by the
    /// name its client registered with.
    pub apps: Vec<String>,
    pub boards: Vec<HeldBoard>,
    pub into_boards: Vec<String>,
    /// The guest's tenant said yes to the site's offers.
    pub offers: bool,
    pub into_offers: bool,
}

/// What becomes of one machine or board.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fate {
    /// It moves; a board takes this name.
    Move(String),
    /// It stays with the closed guest: a machine is revoked.
    Stay,
}

/// The decision about every machine (by stored name) and board (by id) the guest holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub machines: Vec<(String, Fate)>,
    pub boards: Vec<(String, Fate)>,
    pub offers: bool,
}

/// What a move did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    /// The account's name.
    pub into: String,
    pub moved: MoveCounts,
    pub left: MoveCounts,
    pub sessions_ended: u32,
    pub records: Vec<ChainRecord>,
}

#[cfg(test)]
mod tests;
