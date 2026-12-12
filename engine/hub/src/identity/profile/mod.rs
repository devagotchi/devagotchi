//! The person's profile (launch L12): after the claim or a sign-up, the hub's `/welcome` page
//! asks for a username (checked as it is typed), a name and an email, or fills them from Google.
//! The store is `identity/accounts/profile/`; this is its typed API (`http.rs`) and wire
//! types (`model.rs`).

pub mod http;
pub mod model;
