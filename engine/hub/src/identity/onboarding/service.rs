//! The first accounts' decisions above the store: a form's person as the accounts take it, and where
//! the claim stands for a browser (ADR 0020). The offer to make the same login elsewhere is
//! `propagation/service.rs`'s.

use super::model::{ClaimMail, ClaimState, OperatorIn, PersonIn};
use crate::identity::accounts::signup::model::Person;

/// `input` as the accounts take a person.
pub fn person_of(input: PersonIn) -> Person {
    Person {
        username: input.username,
        email: input.email,
        first_name: input.first_name,
        last_name: input.last_name,
        password: input.password,
        age: input.age.map(|age| age.band()),
    }
}

/// The claim's owner as the accounts take a person: staff, asked no age.
pub fn operator_of(input: OperatorIn) -> Person {
    Person {
        username: input.username,
        email: input.email,
        first_name: input.first_name,
        last_name: input.last_name,
        password: input.password,
        age: None,
    }
}

/// Where the claim stands, for a browser signed in as `who` (or no one): `claimable` from the
/// hub's sign-in, `builtin` the built-in account's id, `has_master` whether the hub has its owner.
pub fn claim_state(
    allowed: bool,
    claimable: bool,
    who: Option<&str>,
    builtin: Option<&str>,
    has_master: bool,
) -> ClaimState {
    if !allowed {
        return ClaimState::NotHere;
    }
    if claimable {
        return ClaimState::Open;
    }
    match (who, builtin) {
        (Some(who), Some(builtin)) if who == builtin && !has_master => ClaimState::Master,
        _ => ClaimState::Done,
    }
}

/// Whether the claim page can email a fresh claim link, for a claim in `state`: only while it is
/// open, with whether the install named its owner's address (`owner_email`, never sent) and the hub
/// can send mail (`mail`), so the page offers the button only when it works and otherwise says
/// what is missing.
pub fn claim_mail(
    state: ClaimState,
    owner_email: &str,
    mail: bool,
    minutes: u32,
) -> Option<ClaimMail> {
    (state == ClaimState::Open).then(|| ClaimMail {
        owner_email: crate::identity::accounts::email::normalize_email(owner_email).is_some(),
        mail,
        minutes,
    })
}
