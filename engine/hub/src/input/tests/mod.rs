//! Input's tests, a file per subject, on the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`):
//!
//! - `store`: a request is its account's alone, even beside another account in its tenant; it
//!   is answered once, refuses once past its time and is deleted when the tenant next asks; the
//!   chain names each request and never an answer.
//! - `page`: the page's two endpoints over HTTP, as the page calls them: only the account the
//!   request was made for reads and answers it, from this hub's own pages, while it is open;
//!   a missing or refused answer keeps nothing, and a secret is never echoed.
//!
//! The whole action, an AI's `connection_add` finished on the page, is
//! `crate::connections::tests::ask`.

mod page;
mod store;
