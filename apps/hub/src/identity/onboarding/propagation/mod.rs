//! The one-time offer to make the same login on the suite's other products (ADR 0006, 0020): its
//! typed API (`http.rs`), its seam to the sign-in issuer (`service.rs`) and the person's answer
//! (`store.rs`).

pub mod http;
pub mod service;
pub mod store;
