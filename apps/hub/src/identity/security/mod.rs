//! The Security page (sign-in-and-sessions): where the person is signed in, each place ended
//! from there, and their password changed. The sessions are kept by
//! `identity/accounts/sessions/`, the password by `identity/accounts/passwords/`; this is the
//! page's typed API (`http.rs`), its wire types and the device a user agent names (`model.rs`).

pub mod http;
pub mod model;

#[cfg(test)]
mod tests;
