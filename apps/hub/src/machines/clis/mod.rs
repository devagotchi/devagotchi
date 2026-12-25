//! Installing an AI's command line on a machine (launch L15; operator, 2026-12-12: "install
//! claude, or codex if requested by the user. Claude requires the user to click a link in chat to
//! then approve the installation ... making it effortless ... pulling directly from the source
//! latest stable release").
//!
//! `ai_cli_install` asks the person first: an input request (`input::service`) naming the
//! machine, the vendor's own installer command (stable where the vendor has a channel) and where
//! it comes from. It reaches them as every ask does (the list, the push, the email, the chat's ask
//! card), and they press Install on its page. Asked again with the request, the tool says
//! `approved` and the command to run, which the AI runs with `run` on the person's own machine,
//! as them; then it tells them how to sign in, which each vendor does in the person's browser.
//! Nothing is installed before the person's own press, and the hub never holds their Claude or
//! ChatGPT sign-in.

pub(crate) mod mcp;
pub mod model;
pub(crate) mod service;

#[cfg(test)]
mod tests;
