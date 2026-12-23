//! A server's deployment, run step by step from the runbook's data and shown live to the person
//! it is for, whichever AI drives it.
//!
//! Owns: the plan's reading (`plan`, `deploy/setup.json`), the runs of this process and their
//! records on disk (`run`, `<state>/deploy/runs/<run>.jsonl`), what is scrubbed from what a command
//! prints (`scrub`), the folders a step uploads (`upload`), and the view (`view`: an MCP Apps
//! resource and a page on this computer's loopback).
//! Serves: the run's state and the operator's acts on the page `http://127.0.0.1:<port>/deploy/<run>`
//! (`view::page`); the tools are `devagotchi mcp`'s (`interfaces/mcp/src/adapter/deploy_tools.rs`),
//! which run each command through the machine engine.
//! Settings: none; the plan is the one this build carries.
//! Depends on: `devagotchi-providers` (a catalog link). Runs nothing itself: every command is a
//! job of the machine engine, started by the adapter.

pub mod plan;
pub mod run;
pub mod scrub;
pub mod upload;
pub mod view;
