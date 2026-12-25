//! Root steps (Desktop Commander parity C6; ruling 23c and decision 2; plan
//! `.ai/machines/archive/root-steps.md`): an AI asks `run` for a command `as_root`; the person sees the
//! exact command on their phone and approves it with a passkey; the hub signs the step, and the
//! machine's root helper (`services/machines/root-helper`) runs it once as root, believing only that
//! signature. The broker and the link only carry it.
//!
//! # Owns
//!
//! `machine_root_steps` (migration 0052: each step, its decision, its signed statement and how
//! it ended), and the hub's root-step key, `root_step_key` in `hub_secrets`. Each change is on
//! the tenant's chain (`root_step.requested`, `.approved`, `.denied`, `.expired`, `.ran`).
//!
//! # Serves
//!
//! - `run` with `as_root` (`service`, from `crate::machines::run`), scope `machines.run`.
//! - `/machines/root-steps/{id}`: the step's page, approve with a passkey or deny (`web`).
//! - `/machines/root-steps/key`: the hub's public root-step key, which the installer pins.
//!
//! # Settings
//!
//! None. A root step always takes a passkey (decision 2's default; its other settings are
//! increment 32e). A machine takes root steps only once its root helper is installed there,
//! by root (`install-devagotchi.sh --root-helper`).
//!
//! # Depends on
//!
//! `crate::identity::accounts` (the account, its passkeys, the confirm ceremony),
//! `crate::machines::access` (the account's machine), `crate::machines::link` (the machine),
//! `crate::clients::notify::push` (the phone), `crate::ops::audit`.

pub mod model;
pub mod service;
pub mod store;
#[cfg(test)]
mod tests;
pub(crate) mod web;
