//! The database's tests, a file per subject: how its answers are made from what was read
//! (`service`, no IO), and both endpoints over HTTP as Cloud Admin calls them, with `/healthz`, on
//! the test Postgres (`http`).

mod http;
mod service;
