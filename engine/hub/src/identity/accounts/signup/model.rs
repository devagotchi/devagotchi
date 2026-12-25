//! What every account says about its person, and the rules it is held to (ADR 0020; the operator,
//! 2026-12-22: "we require both [username and email], first and last name, email, over 18 years of
//! age, 16 for free tier"). No IO here.
//!
//! - A username AND an email, both required; either signs in with the password.
//! - A first and a last name, each 1 to 64 printable characters; the account's display name is the
//!   two together.
//! - An age attestation, of a customer: 18 or older, or 16 or older on a free plan (by the plan
//!   the person signs up to). Kept as what was attested, the threshold that applied and when:
//!   never a date of birth. Someone under the threshold is refused in plain words, and nothing is
//!   made. The hub's owner is staff, not a customer, and is asked none (the operator, 2026-12-25:
//!   the ops side asks no customer field such as age; ADR 0020, amended that day).

use devagotchi_contracts::{BridgeError, BridgeResult};

/// The age a free plan asks for, and every other.
pub const FREE_AGE: u8 = 16;
pub const ADULT_AGE: u8 = 18;

/// What a person attested about their age, as the form asks it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgeBand {
    EighteenOrOlder,
    SixteenOrSeventeen,
    UnderSixteen,
}

impl AgeBand {
    /// The youngest age the band is sure to be: 18, 16, or none.
    fn at_least(self) -> Option<u8> {
        match self {
            AgeBand::EighteenOrOlder => Some(ADULT_AGE),
            AgeBand::SixteenOrSeventeen => Some(FREE_AGE),
            AgeBand::UnderSixteen => None,
        }
    }
}

/// An attestation as it is kept: what was attested (`18_or_older`, `16_or_older`) and the
/// threshold that applied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attestation {
    pub attested: &'static str,
    pub threshold: u8,
}

/// `band` held to `threshold` (16 or 18): what to keep, or `too_young` in plain words.
pub fn attest(band: AgeBand, threshold: u8) -> BridgeResult<Attestation> {
    match band.at_least() {
        Some(age) if age >= threshold => Ok(Attestation {
            attested: if age >= ADULT_AGE {
                "18_or_older"
            } else {
                "16_or_older"
            },
            threshold,
        }),
        _ if threshold <= FREE_AGE => Err(BridgeError::new(
            "too_young",
            format!(
                "You need to be {threshold} or older to make an account here. Nothing was saved."
            ),
        )),
        _ => Err(BridgeError::new(
            "too_young",
            format!(
                "You need to be {threshold} or older for this account. Nothing was saved; on a free plan, 16 is enough."
            ),
        )),
    }
}

/// A first or last name as kept: trimmed, 1 to 64 printable characters, or `invalid_name`.
pub fn check_part(which: &str, name: &str) -> BridgeResult<String> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
        return Err(BridgeError::new(
            "invalid_name",
            format!("your {which} name is 1 to 64 characters on one line"),
        ));
    }
    Ok(name.to_string())
}

/// A person as a sign-up form gives them: a customer with their age attested, or the hub's owner
/// (the claim's second step), who is asked none (`age: None`).
#[derive(Debug, Clone)]
pub struct Person {
    pub username: String,
    pub email: String,
    pub first_name: String,
    pub last_name: String,
    pub password: String,
    pub age: Option<AgeBand>,
}

/// Never prints the password.
impl std::fmt::Display for Person {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} <{}>", self.username, self.email)
    }
}

/// What an account still lacks of what every account says: what a profile gate asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Missing {
    pub username: bool,
    pub email: bool,
    pub names: bool,
    pub age: bool,
}

impl Missing {
    pub fn any(self) -> bool {
        self.username || self.email || self.names || self.age
    }
}
