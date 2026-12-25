//! System: the clock and the random bytes every domain uses.
//!
//! # Owns
//!
//! No table.
//!
//! # Serves
//!
//! Every domain: [`now_secs`], [`random`].
//!
//! # Settings
//!
//! None.
//!
//! # Depends on
//!
//! The operating system's clock and its random source.

mod service;

pub use service::{now_secs, random};
