//! The staff's notes (`notes/`), a file per subject: kept with their author, deleted by them alone,
//! on the hub's chain without their words (`kept`); and the database's own wall around them, the
//! staff's permissions (`wall`). On the test Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`).

mod kept;
mod wall;
