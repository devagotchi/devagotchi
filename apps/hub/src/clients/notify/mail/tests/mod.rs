//! The mail tests: the SMTP adapter against stand-in mail servers, every API adapter through one
//! conformance suite against its vendor's stand-in, the request each sends, the domain's records,
//! and Settings › Email over HTTP on Postgres. No vendor is ever called.

mod acts;
mod conformance;
mod http;
mod records;
mod requests;
mod smtp;
pub(crate) mod stand_in;
