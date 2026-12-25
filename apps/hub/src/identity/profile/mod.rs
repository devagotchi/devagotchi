//! The person's profile (launch L12): after the claim or a sign-up, the hub's `/welcome` page
//! asks for a username (checked as it is typed), a name and an email, or fills them from Google.
//! The store is `identity/accounts/profile/`; this is its typed API (`http.rs`) and wire
//! types (`model.rs`). Which fields each kind of account is asked is `fields/`: a declarative
//! account profile the operator sets in Cloud Admin (POA&M 325).

pub mod fields;
pub mod http;
pub mod model;
