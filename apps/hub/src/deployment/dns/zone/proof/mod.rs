//! Proof that an adapter works against its vendor's real service, not only its stand-in: one TXT
//! record under a test label made, read, changed and deleted with the operator's own credentials
//! (`service::run`), and the record of each such run kept beside the adapter
//! (`zone/<vendor>/proof.json`, [`model::Proof`]), which is what releases the adapter
//! (`super::tried`): an adapter with no passing run opens only while `dns.untried_adapters` is
//! on for the caller.
//!
//! The run is the same code the conformance suite runs against every stand-in
//! (`dns/tests/conformance.rs`), so a run that passes there and fails against the vendor names a
//! difference between the vendor and its documentation. Against a real account it is the
//! operator's to start, on their own terminal, with their own token: `devagotchi hub dns prove`
//! (`cli`), or every provider in turn with `tests/dns_live.py`, which records each passing run in
//! the adapter's `proof.json`. Nothing here is run against a real account by the repository's
//! tests or CI.
//!
//! # Owns
//!
//! The proof records, in the repository (`zone/<vendor>/proof.json`); nothing at run time.
//!
//! # Serves
//!
//! [`service::run`], to `cli` and the conformance suite; [`model::released`], to `super::tried`.
//!
//! # Settings
//!
//! None: the provider, the domain and the credentials are the operator's.
//!
//! # Depends on
//!
//! `super` (the adapter, opened), `crate::engine::system::random` (the value written).

pub mod cli;
pub mod model;
pub mod service;
