//! The decisions of a move (`connect-scopes-and-guest-merge.md` §B), from what the guest
//! holds (`Holdings`) and the person's answers; `identity::service::move_guest` asks them.
//!
//! - Only a guest moves (B5): an account made on first connect, never secured, live, its
//!   tenant its own and in no organisation but the account's. The account is not disabled,
//!   and is not the guest.
//! - A name both use is a clash: the preview lists each, and the confirm must answer every one
//!   with a choice it takes. There is no default; a missing answer refuses, and nothing is
//!   written.

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::{Fate, Holdings, Plan};
use crate::identity::model::{
    Clash, ClashAnswer, ClashChoice, ClashKind, MoveCounts, MoveGuestPreview, MovingItem,
    OffersMove,
};

fn refused(code: &str, message: impl Into<String>) -> BridgeError {
    BridgeError::new(code, message)
}

fn size(n: usize) -> u32 {
    u32::try_from(n).unwrap_or(u32::MAX)
}

/// Rule B5: who may move into whom.
fn admit(holdings: &Holdings) -> BridgeResult<()> {
    let (guest, into) = (&holdings.guest, &holdings.into);
    if guest.id == into.id {
        return Err(refused(
            "same_account",
            "this browser is signed in to that account already: there is nothing to move",
        ));
    }
    if !guest.provisional || guest.disabled_at.is_some() || holdings.lapsed {
        return Err(refused(
            "not_a_guest",
            "only a guest account (made when an AI connected, never secured) moves into another",
        ));
    }
    if into.disabled_at.is_some() {
        return Err(refused(
            "account_disabled",
            format!("{} is disabled", into.name),
        ));
    }
    if holdings.shared {
        return Err(refused(
            "guest_in_organisation",
            "this guest account belongs to an organisation: it moves only into its own person's account",
        ));
    }
    Ok(())
}

/// The name a board of the guest's takes when both are kept: `<name>-2`, `-3` and on, the
/// first that neither account uses.
fn both_name(name: &str, holdings: &Holdings) -> String {
    let used = |candidate: &str| {
        holdings.into_boards.iter().any(|b| b == candidate)
            || holdings.boards.iter().any(|b| b.name == candidate)
    };
    (2..)
        .map(|n| {
            let suffix = format!("-{n}");
            let room = 63usize.saturating_sub(suffix.len());
            let base: String = name.chars().take(room).collect();
            format!("{}{suffix}", base.trim_end_matches('-'))
        })
        .find(|candidate| !used(candidate))
        .expect("an unused name")
}

/// The names the guest and the account both use. A machine keeps the name it joined with,
/// which its own link uses, so it cannot be renamed: kept both, it is reached by its full
/// stored name. A board takes any free name.
pub(crate) fn clashes(holdings: &Holdings) -> Vec<Clash> {
    let machines = holdings
        .machines
        .iter()
        .filter(|m| holdings.into_machines.contains(&m.shown))
        .map(|m| Clash {
            kind: ClashKind::Machine,
            name: m.shown.clone(),
            choices: vec![ClashChoice::KeepYours, ClashChoice::KeepBoth],
            both_as: m.stored.clone(),
        });
    let boards = holdings
        .boards
        .iter()
        .filter(|b| holdings.into_boards.contains(&b.name))
        .map(|b| Clash {
            kind: ClashKind::Board,
            name: b.name.clone(),
            choices: vec![
                ClashChoice::KeepYours,
                ClashChoice::Rename,
                ClashChoice::KeepBoth,
            ],
            both_as: both_name(&b.name, holdings),
        });
    machines.chain(boards).collect()
}

fn plural(n: usize, one: &str) -> String {
    match n {
        1 => format!("1 {one}"),
        n => format!("{n} {one}s"),
    }
}

/// What moving `holdings`' guest would do. It writes nothing.
pub(crate) fn preview(holdings: &Holdings) -> BridgeResult<MoveGuestPreview> {
    admit(holdings)?;
    let clashes = clashes(holdings);
    let both_as = |name: &str| {
        clashes
            .iter()
            .find(|c| c.kind == ClashKind::Board && c.name == name)
            .map(|c| c.both_as.clone())
    };
    let offers = match (holdings.offers, holdings.into_offers) {
        (false, _) => OffersMove::None,
        (true, false) => OffersMove::Moves,
        (true, true) => OffersMove::YoursKept,
    };
    let into = &holdings.into.name;
    let mut message = format!(
        "Move what your guest account holds into {into}: {}, {} and {}{}. Your AI apps keep working, as {into}, with the permissions and the session end they have now; the guest account then closes.",
        plural(holdings.machines.len(), "machine"),
        plural(holdings.apps.len(), "connected AI app"),
        plural(holdings.boards.len(), "board"),
        if offers == OffersMove::Moves {
            ", with your yes to the offers"
        } else {
            ""
        },
    );
    match clashes.len() {
        0 => {}
        1 => message.push_str(&format!(
            " 1 of its names is already used in {into}: choose what happens to it before it moves."
        )),
        n => message.push_str(&format!(
            " {n} of its names are already used in {into}: choose for each before it moves."
        )),
    }
    Ok(MoveGuestPreview {
        guest: holdings.guest.name.clone(),
        into: into.clone(),
        counts: MoveCounts {
            machines: size(holdings.machines.len()),
            apps: size(holdings.apps.len()),
            boards: size(holdings.boards.len()),
            offers: u32::from(offers == OffersMove::Moves),
        },
        machines: holdings
            .machines
            .iter()
            .map(|m| MovingItem {
                name: m.shown.clone(),
                after: m.stored.clone(),
            })
            .collect(),
        apps: holdings.apps.clone(),
        boards: holdings
            .boards
            .iter()
            .map(|b| MovingItem {
                name: b.name.clone(),
                after: both_as(&b.name).unwrap_or_else(|| b.name.clone()),
            })
            .collect(),
        offers,
        clashes,
        message,
    })
}

/// Each answer names a clash once, with a choice it takes; every clash has an answer.
fn check_answers(clashes: &[Clash], answers: &[ClashAnswer]) -> BridgeResult<()> {
    for (n, answer) in answers.iter().enumerate() {
        let Some(clash) = clashes
            .iter()
            .find(|c| c.kind == answer.kind && c.name == answer.name)
        else {
            return Err(refused(
                "clash_unknown",
                format!("{:?} is not a name both accounts use", answer.name),
            ));
        };
        if answers[..n]
            .iter()
            .any(|a| a.kind == answer.kind && a.name == answer.name)
        {
            return Err(refused(
                "clash_unknown",
                format!("{:?} is answered twice", answer.name),
            ));
        }
        if !clash.choices.contains(&answer.choice) {
            return Err(refused(
                "choice_unavailable",
                format!(
                    "{:?} takes {:?}, not {:?}: a machine keeps the name it joined with",
                    answer.name, clash.choices, answer.choice
                ),
            ));
        }
        if (answer.choice == ClashChoice::Rename) != answer.rename.is_some() {
            return Err(refused(
                "invalid_request",
                "a new name goes with `rename`, and only with it",
            ));
        }
    }
    let unanswered: Vec<&str> = clashes
        .iter()
        .filter(|c| !answers.iter().any(|a| a.kind == c.kind && a.name == c.name))
        .map(|c| c.name.as_str())
        .collect();
    if !unanswered.is_empty() {
        return Err(refused(
            "clash_unanswered",
            format!(
                "choose what happens to {}: each is a name both accounts use",
                unanswered.join(", ")
            ),
        ));
    }
    Ok(())
}

/// What becomes of each part of the guest's, from the person's answers: every clash answered
/// once, with a choice it takes, and every board's name after free and valid.
pub(crate) fn plan(holdings: &Holdings, answers: &[ClashAnswer]) -> BridgeResult<Plan> {
    admit(holdings)?;
    let clashes = clashes(holdings);
    check_answers(&clashes, answers)?;
    let answer =
        |kind: ClashKind, name: &str| answers.iter().find(|a| a.kind == kind && a.name == name);
    let machines = holdings
        .machines
        .iter()
        .map(|m| match answer(ClashKind::Machine, &m.shown) {
            Some(a) if a.choice == ClashChoice::KeepYours => (m.stored.clone(), Fate::Stay),
            _ => (m.stored.clone(), Fate::Move(m.stored.clone())),
        })
        .collect();
    let mut boards = Vec::new();
    let mut taken: Vec<String> = holdings.into_boards.clone();
    for board in &holdings.boards {
        let both_as = clashes
            .iter()
            .find(|c| c.kind == ClashKind::Board && c.name == board.name)
            .map(|c| c.both_as.clone());
        let after = match answer(ClashKind::Board, &board.name) {
            Some(a) if a.choice == ClashChoice::KeepYours => {
                boards.push((board.id.clone(), Fate::Stay));
                continue;
            }
            Some(a) if a.choice == ClashChoice::Rename => a.rename.clone().unwrap_or_default(),
            Some(_) => both_as.unwrap_or_else(|| board.name.clone()),
            None => board.name.clone(),
        };
        if !devagotchi_agenticff::valid_name(&after) {
            return Err(refused(
                "invalid_name",
                format!(
                    "{after:?} is not a board name: 1 to 63 lowercase letters, digits and dashes"
                ),
            ));
        }
        if taken.contains(&after) {
            return Err(refused(
                "name_taken",
                format!("{after:?} is already a board's name there"),
            ));
        }
        taken.push(after.clone());
        boards.push((board.id.clone(), Fate::Move(after)));
    }
    Ok(Plan {
        machines,
        boards,
        offers: holdings.offers && !holdings.into_offers,
    })
}
