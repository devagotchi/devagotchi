//! The updates domain's alerts: what the host's updater reports that the people who run the hub
//! must hear (a rollback, a failed update, a failed backup), in `/healthz` and on their phones
//! (`service.rs`). Its state is the domain's `Updates`; what it remembers is in `../store.rs`.

pub mod service;
