//! Requests: what a visitor of the site asks the service's staff for on its Talk to an expert page
//! (POA&M 317): help getting set up, a hub the service runs for them, help with their own server,
//! or a question. The page is the site's (`site::web::expert`, its words the site's); this is where
//! a request is checked, held to the hour's limits, kept, listed for staff, answered (by email when
//! the hub sends mail) or closed, and where the hub's owner is told of a new one by email. It is
//! the feedback domain's one inbox: a person telling whoever runs the hub what they need.
//!
//! # Owns
//!
//! In the hub's Postgres: `feedback_requests` (migration 0076), each request, kept until a year
//! after it is answered or closed, and `feedback_request_sources`, a keyed hash of each request's
//! network address for an hour (the limits). The hub's, not a tenant's. Every change is on the
//! hub's audit chain (`feedback.requested`, `feedback.answered`, `feedback.closed`), with the
//! request's id and kind, never the visitor's words or address.
//!
//! # Serves
//!
//! - [`service::Requests::ask`], for the page's form (`POST /expert`): [`service::PER_SOURCE_PER_HOUR`]
//!   requests an hour from one address and [`service::PER_HOUR`] from everyone; a field people
//!   never see that a program fills is refused.
//! - Its typed API (`http::ENDPOINTS`), for Cloud Admin › Requests
//!   (`apps/web/src/routes/(cloud)/cloud/requests/expert/`): `feedback_requests_list` with
//!   `requests:read`, `feedback_request_answer` and `feedback_request_close` with `requests:answer`.
//! - [`service::tell_owner`]: the email to the hub's owner address about a new request.
//!
//! # Settings
//!
//! None of its own: the owner address is `identity.owner_email` (Cloud Admin › Settings), the mail
//! the hub's (`notify::mail`); without either, requests are only listed.
//!
//! # Depends on
//!
//! `identity::accounts` (the store, the hub's key, the names of staff, the home tenant's chain),
//! `authz` (the gate), `notify::mail` (the emails), `site` (the words of the emails).

pub mod http;
pub mod model;
pub mod service;
pub mod store;

#[cfg(test)]
mod tests;
