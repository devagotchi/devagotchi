//! Flags' tests, a file per subject: the evaluator (`evaluate.rs`, each flag on and off), the
//! release flags' last days (`release.rs`), the keeping on Postgres with its chain and its notice
//! to every hub process (`store.rs`), and the endpoints with the gate they put on others
//! (`api.rs`).

mod api;
mod evaluate;
mod release;
mod store;
