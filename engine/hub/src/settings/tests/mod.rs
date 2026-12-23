//! The hub's settings as typed endpoints (`settings/http.rs`), over HTTP as the router serves
//! them, on the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

mod api;
mod sign_up_start;
