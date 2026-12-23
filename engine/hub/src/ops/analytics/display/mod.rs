//! What Activity may show (ADR 0027 point 5, the display rules; 0027-f): the measurements the
//! hub keeps (visits, sign-up milestones, what the spaces used), held to the rules before they
//! leave the engine. A group of fewer than five is never shown: it reads "fewer than 5", and a
//! count that would let it be worked out from a total is withheld beside it. Each space's own
//! figures only for staff who may read customers. Pure: `ops::analytics::http` reads the
//! measurements and asks here what to answer.
//!
//! # Owns
//!
//! No table: it reads what `ops::analytics` keeps (`analytics_daily`, `analytics_events`,
//! `analytics_views`, `analytics_usage`) through `report` and `store`.
//!
//! # Serves
//!
//! `service::activity`, the answer `ops_insights_get` gives Cloud Admin › Activity, and the
//! rules it applies (`service::list`, `service::alone`), for any other view that shows counts of
//! people.
//!
//! # Settings
//!
//! None: the smallest group shown is the decision's (five, `service::SMALLEST`), not a setting.
//!
//! # Depends on
//!
//! `ops::analytics` (the report, the usage rows, the days); the answer's types are its `model`.

pub mod model;
pub mod service;

#[cfg(test)]
mod tests;
