//! Connections' tests, a file per subject, on the test Postgres
//! (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).
//!
//! - `agents`: a person adds a connection on the page; an agent lists it and calls it through
//!   the hub, and its key never leaves the hub.

mod agents;
