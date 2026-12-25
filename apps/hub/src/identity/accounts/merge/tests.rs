//! The decisions of a move, from what a guest holds and the person's answers: who may move
//! (rule B5), what each clash takes, and that no clash has a default. No store: these run
//! everywhere. The move itself is held on Postgres by `identity/tests/move_guest.rs`.

use super::*;
use crate::identity::model::{ClashAnswer, ClashChoice, ClashKind, OffersMove};
use devagotchi_contracts::BridgeResult;

const GUEST: &str = "acct_aaaaaaaaaaaaaaaaaaaaaaaaaa";
const INTO: &str = "acct_bbbbbbbbbbbbbbbbbbbbbbbbbb";

fn account(id: &str, tenant: &str, provisional: bool) -> Account {
    Account {
        id: id.to_string(),
        name: if provisional { "New account" } else { "Sam" }.to_string(),
        tenant: tenant.to_string(),
        provisional,
        ..Account::default()
    }
}

/// A guest with one machine (`laptop`), one connected app, one board (`notes`) and a yes to
/// the offers, and an account that has none of them.
fn holdings() -> Holdings {
    Holdings {
        guest: account(GUEST, "t-00000000-0000-4000-8000-00000000000a", true),
        into: account(INTO, "t-00000000-0000-4000-8000-00000000000b", false),
        shared: false,
        lapsed: false,
        machines: vec![HeldMachine {
            stored: "t000000000000-laptop".to_string(),
            shown: "laptop".to_string(),
        }],
        into_machines: Vec::new(),
        apps: vec!["Claude".to_string()],
        boards: vec![HeldBoard {
            id: "b-1".to_string(),
            name: "notes".to_string(),
        }],
        into_boards: Vec::new(),
        offers: true,
        into_offers: false,
    }
}

/// `holdings`, with the account using both names already.
fn clashing() -> Holdings {
    Holdings {
        into_machines: vec!["laptop".to_string()],
        into_boards: vec!["notes".to_string()],
        ..holdings()
    }
}

fn answer(kind: ClashKind, name: &str, choice: ClashChoice, rename: Option<&str>) -> ClashAnswer {
    ClashAnswer {
        kind,
        name: name.to_string(),
        choice,
        rename: rename.map(str::to_string),
    }
}

fn refusal(result: BridgeResult<Plan>) -> String {
    result.expect_err("refused").code
}

#[test]
fn a_guest_with_no_clash_moves_everything_as_it_is() {
    let plan = plan(&holdings(), &[]).unwrap();
    assert_eq!(
        plan.machines,
        [(
            "t000000000000-laptop".to_string(),
            Fate::Move("t000000000000-laptop".to_string())
        )]
    );
    assert_eq!(
        plan.boards,
        [("b-1".to_string(), Fate::Move("notes".to_string()))]
    );
    assert!(plan.offers);
    let preview = preview(&holdings()).unwrap();
    assert_eq!(
        (
            preview.counts.machines,
            preview.counts.apps,
            preview.counts.boards,
            preview.counts.offers
        ),
        (1, 1, 1, 1)
    );
    assert_eq!(preview.offers, OffersMove::Moves);
    assert!(preview.clashes.is_empty());
    assert_eq!(preview.machines[0].after, "t000000000000-laptop");
    assert_eq!(preview.boards[0].after, "notes");
    assert!(
        preview
            .message
            .contains("1 machine, 1 connected AI app and 1 board"),
        "{}",
        preview.message
    );
}

#[test]
fn only_a_live_guest_moves_and_only_into_another_live_account_of_its_own_person() {
    let cases: [(&str, Holdings); 6] = [
        (
            "same_account",
            Holdings {
                into: account(GUEST, "t-00000000-0000-4000-8000-00000000000a", true),
                ..holdings()
            },
        ),
        (
            "not_a_guest",
            Holdings {
                guest: account(GUEST, "t-00000000-0000-4000-8000-00000000000a", false),
                ..holdings()
            },
        ),
        (
            "not_a_guest",
            Holdings {
                lapsed: true,
                ..holdings()
            },
        ),
        (
            "not_a_guest",
            Holdings {
                guest: Account {
                    disabled_at: Some(1),
                    ..holdings().guest
                },
                ..holdings()
            },
        ),
        (
            "account_disabled",
            Holdings {
                into: Account {
                    disabled_at: Some(1),
                    ..holdings().into
                },
                ..holdings()
            },
        ),
        (
            "guest_in_organisation",
            Holdings {
                shared: true,
                ..holdings()
            },
        ),
    ];
    for (code, holdings) in cases {
        assert_eq!(refusal(plan(&holdings, &[])), code);
        assert_eq!(
            preview(&holdings).unwrap_err().code,
            code,
            "the preview refuses too"
        );
    }
}

#[test]
fn a_clash_has_no_default_and_a_missing_answer_is_refused() {
    let holdings = clashing();
    let preview = preview(&holdings).unwrap();
    assert_eq!(preview.clashes.len(), 2, "{:?}", preview.clashes);
    let machine = &preview.clashes[0];
    assert_eq!(
        (machine.kind, machine.name.as_str()),
        (ClashKind::Machine, "laptop")
    );
    assert_eq!(
        machine.choices,
        [ClashChoice::KeepYours, ClashChoice::KeepBoth]
    );
    assert_eq!(machine.both_as, "t000000000000-laptop");
    let board = &preview.clashes[1];
    assert_eq!(
        (board.kind, board.name.as_str()),
        (ClashKind::Board, "notes")
    );
    assert_eq!(
        board.choices,
        [
            ClashChoice::KeepYours,
            ClashChoice::Rename,
            ClashChoice::KeepBoth
        ]
    );
    assert_eq!(board.both_as, "notes-2");
    assert!(
        preview.message.contains("2 of its names"),
        "{}",
        preview.message
    );

    let missing = plan(&holdings, &[]).unwrap_err();
    assert_eq!(missing.code, "clash_unanswered");
    assert!(
        missing.message.contains("laptop") && missing.message.contains("notes"),
        "{}",
        missing.message
    );
    let one = [answer(
        ClashKind::Machine,
        "laptop",
        ClashChoice::KeepYours,
        None,
    )];
    assert_eq!(refusal(plan(&holdings, &one)), "clash_unanswered");
}

#[test]
fn an_answer_names_a_clash_once_with_a_choice_it_takes() {
    let holdings = clashing();
    let board = answer(ClashKind::Board, "notes", ClashChoice::KeepBoth, None);
    let cases: [(&str, Vec<ClashAnswer>); 5] = [
        (
            "choice_unavailable",
            vec![
                answer(
                    ClashKind::Machine,
                    "laptop",
                    ClashChoice::Rename,
                    Some("desk"),
                ),
                board.clone(),
            ],
        ),
        (
            "invalid_request",
            vec![
                answer(ClashKind::Machine, "laptop", ClashChoice::KeepBoth, None),
                answer(ClashKind::Board, "notes", ClashChoice::Rename, None),
            ],
        ),
        (
            "invalid_request",
            vec![
                answer(
                    ClashKind::Machine,
                    "laptop",
                    ClashChoice::KeepYours,
                    Some("x"),
                ),
                board.clone(),
            ],
        ),
        (
            "clash_unknown",
            vec![
                answer(ClashKind::Machine, "desk", ClashChoice::KeepYours, None),
                answer(ClashKind::Machine, "laptop", ClashChoice::KeepYours, None),
                board.clone(),
            ],
        ),
        (
            "clash_unknown",
            vec![
                answer(ClashKind::Machine, "laptop", ClashChoice::KeepYours, None),
                answer(ClashKind::Machine, "laptop", ClashChoice::KeepBoth, None),
                board.clone(),
            ],
        ),
    ];
    for (code, answers) in cases {
        assert_eq!(refusal(plan(&holdings, &answers)), code, "{answers:?}");
    }
}

#[test]
fn each_choice_does_what_it_says() {
    let holdings = clashing();
    let kept = plan(
        &holdings,
        &[
            answer(ClashKind::Machine, "laptop", ClashChoice::KeepYours, None),
            answer(ClashKind::Board, "notes", ClashChoice::KeepYours, None),
        ],
    )
    .unwrap();
    assert_eq!(
        kept.machines[0].1,
        Fate::Stay,
        "the guest's machine is revoked"
    );
    assert_eq!(
        kept.boards[0].1,
        Fate::Stay,
        "the guest's board stays behind"
    );

    let both = plan(
        &holdings,
        &[
            answer(ClashKind::Machine, "laptop", ClashChoice::KeepBoth, None),
            answer(ClashKind::Board, "notes", ClashChoice::KeepBoth, None),
        ],
    )
    .unwrap();
    assert_eq!(
        both.machines[0].1,
        Fate::Move("t000000000000-laptop".to_string())
    );
    assert_eq!(both.boards[0].1, Fate::Move("notes-2".to_string()));

    let machine = answer(ClashKind::Machine, "laptop", ClashChoice::KeepBoth, None);
    let renamed = |name: &str| {
        plan(
            &holdings,
            &[
                machine.clone(),
                answer(ClashKind::Board, "notes", ClashChoice::Rename, Some(name)),
            ],
        )
    };
    assert_eq!(
        renamed("old-notes").unwrap().boards[0].1,
        Fate::Move("old-notes".to_string())
    );
    assert_eq!(refusal(renamed("notes")), "name_taken");
    assert_eq!(refusal(renamed("Old Notes")), "invalid_name");
}

#[test]
fn the_name_both_keep_is_free_in_both_accounts() {
    let holdings = Holdings {
        into_boards: vec!["notes".to_string(), "notes-2".to_string()],
        boards: vec![
            HeldBoard {
                id: "b-1".to_string(),
                name: "notes".to_string(),
            },
            HeldBoard {
                id: "b-2".to_string(),
                name: "notes-3".to_string(),
            },
        ],
        ..holdings()
    };
    let clashes = service::clashes(&holdings);
    assert_eq!(clashes.len(), 1);
    assert_eq!(clashes[0].both_as, "notes-4");
}

#[test]
fn the_offers_move_only_where_the_account_said_no_yes_of_its_own() {
    let kept = Holdings {
        into_offers: true,
        ..holdings()
    };
    assert!(!plan(&kept, &[]).unwrap().offers);
    assert_eq!(preview(&kept).unwrap().offers, OffersMove::YoursKept);
    let none = Holdings {
        offers: false,
        ..holdings()
    };
    assert!(!plan(&none, &[]).unwrap().offers);
    assert_eq!(preview(&none).unwrap().offers, OffersMove::None);
}

#[test]
fn a_moved_machine_is_known_by_the_name_its_guest_gave_it() {
    use crate::commercial::tenancy::machines::untagged;
    assert_eq!(untagged("t0a1b2c3d4e5f-laptop"), Some("laptop"));
    assert_eq!(
        untagged("t0a1b2c3d4e5f-t0a1b2c3d4e5f-x"),
        Some("t0a1b2c3d4e5f-x")
    );
    for name in [
        "laptop",
        "t0A1B2C3D4E5F-laptop",
        "t0a1b2c3d4e5-laptop",
        "t0a1b2c3d4e5f",
    ] {
        assert_eq!(untagged(name), None, "{name}");
    }
}
