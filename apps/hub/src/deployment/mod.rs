//! Deployment: the hub's addresses and how it runs and stays current: its host names (`hosts`),
//! the DNS records it keeps at a provider (`dns`), the composed server it starts (`serve`) and its
//! updates (`updates`). The service of ADR 0034's category `deployment`.
//!
//! # Owns
//!
//! Each sub-domain's own tables: `hosts`' `hosts_`; `dns`, `serve` and `updates` as their front doors say.
//!
//! # Serves
//!
//! Settings › DNS and Hosts (`dns`, `hosts`), Settings › Updates (`updates`), and the composed
//! server, every route and the background work it starts (`serve`).
//!
//! # Settings
//!
//! Each sub-domain's, as its front door says.
//!
//! # Depends on
//!
//! The domains each sub-domain names in its front door.
//!
//! Card: `.ai/deployment/README.md`.
pub mod dns;
pub mod hosts;
pub mod serve;
pub mod updates;
