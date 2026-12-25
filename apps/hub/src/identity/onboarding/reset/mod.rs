//! Password reset by email (ADR 0020): its typed API; the link and its rules are
//! `identity::accounts::reset`'s, the mail the hub's one sender's (`crate::clients::notify::mail`).

pub mod http;
