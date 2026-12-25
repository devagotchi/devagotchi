//! Names (the cloud plan's decision 5): what a hub calls a tenant, an account and a person, never
//! their email. The friendly random name a new tenant gets as its address (`quiet-falcon-17`,
//! tenant addresses C12), the rule every address label keeps, and the site's word list
//! (`content/names.json`, C13) every username and display name is checked against:
//!
//! - A **username** is a label in the one namespace of addresses (taken on one suffix, taken on
//!   all: `tenancy::hosts`). It may not read as a reserved name, nor hold a blocked word.
//! - A **display name** (an account's name, a person's preferred name, an organisation's) may
//!   not be an email address, nor hold a blocked word.
//! - Look-alikes do not hide a word: a name is folded first (`fold`: compatibility forms,
//!   accents, case, letters of other scripts and digits that pass for Latin ones, separators).
//! - A refusal says why: `name_reserved` names the name it reads as, `name_blocked` and
//!   `name_is_email` say what to change. A blocked word is never repeated back.
//! - Email is a sign-in identity and private: never a name, never the default one. A sign-in
//!   provider's name that is an email or holds a blocked word is not used.
//!
//! # Owns
//!
//! Nothing stored: the words a random name is made of, the label rule, the fold, and the
//! checks. The word list is the site's (`crate::site`), not the code's.
//!
//! # Serves
//!
//! `random_name`, `valid_label` and `NamesFile::clean` for `crate::commercial::tenancy::hosts`;
//! `NamesFile::check_username` for a username; `NamesFile::check_display` for every display
//! name the hub takes (`identity::accounts`, `identity::preferences`, `tenancy::orgs`).
//!
//! # Settings
//!
//! None here: `content/names.json` in the site directory.
//!
//! # Depends on
//!
//! Nothing.

pub mod model;
#[cfg(test)]
mod tests;

pub use model::{NamesFile, looks_like_email, random_name, valid_label};
