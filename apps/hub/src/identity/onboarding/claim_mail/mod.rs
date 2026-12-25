//! A fresh claim link by email (ADR 0020, amended 2026-12-23): the claim page's "Email me a fresh
//! claim link", so a person whose link expired, or who has the hub's address and no link, needs no
//! terminal and no SSH. It goes only to the address the install named as its owner's
//! (`identity.owner_email`, `install.sh --owner-email`), never to one typed on the page, as
//! Discourse mails its first admin's activation only to the install's `DISCOURSE_DEVELOPER_EMAILS`.
//!
//! Owns no table: the code is `identity::accounts::claim`'s (`auth_claim_codes` and the kept file),
//! the limits and the record the home tenant's chain (`account.claim_mailed`).
//! Serves `identity_claim_mail` (`http.rs`).
//! Settings: `identity.owner_email` (`config::live`), pinned by `DEVAGOTCHI_HUB_OWNER_EMAIL`.
//! Depends on `identity::accounts::claim` (the code and its limits), the hub's mail server
//! (`crate::clients::notify::mail`, the email provider in use or the install's server) and `identity::cli::link_of` (the
//! link on the hub's proven sign-in name).
//!
//! Category card: `.ai/identity/README.md`.

pub mod http;
