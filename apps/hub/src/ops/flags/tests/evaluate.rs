//! The one evaluator (`service::evaluate`, `Flags::get`): every flag the hub declares, off and on
//! (measurement.md, "Tested both ways"), by where it runs and by the rules staff set; why each
//! answer is what it is (OpenFeature's reasons); and the rules a change may hold.

use std::collections::BTreeSet;

use devagotchi_contracts::Edition;

use crate::ops::flags::model::{
    Condition, Context, ErrorCode, Fixed, Flag, FlagType, Kind, Reason, Rule, Value, find, registry,
};
use crate::ops::flags::service::{Flags, evaluate, invalid};

fn at(edition: Edition, channel: &str) -> Context {
    Context::hub(edition, channel, channel)
}

fn account(id: &str, edition: Edition, channel: &str) -> Context {
    Context {
        account: Some(id.into()),
        ..at(edition, channel)
    }
}

fn rule(when: Vec<Condition>, on: bool) -> Rule {
    Rule {
        when,
        value: Value::Bool(on),
    }
}

#[test]
fn every_key_is_its_domain_then_its_name_and_declared_once() {
    let mut keys = BTreeSet::new();
    for flag in registry() {
        let (domain, name) = flag.key.split_once('.').expect("<domain>.<name>");
        let plain = |part: &str| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        };
        assert!(plain(domain) && plain(name), "{}", flag.key);
        assert_eq!(flag.owner(), domain);
        assert!(keys.insert(flag.key), "{} is declared twice", flag.key);
        assert!(
            !flag.label.is_empty() && !flag.off.is_empty(),
            "{}",
            flag.key
        );
        assert_eq!(find(flag.key), Some(flag));
    }
    assert!(keys.len() >= 4, "{keys:?}");
}

#[test]
fn every_release_flag_is_off_on_the_hosted_services_builds_and_on_where_it_is_built() {
    for flag in registry().filter(|flag| matches!(flag.kind, Kind::Release { .. })) {
        for channel in ["main", "release"] {
            let off = evaluate(flag, &[], &at(Edition::Hosted, channel));
            assert!(!off.on(), "{} on the hosted service's {channel}", flag.key);
            assert_eq!(off.reason, Reason::Default, "{}", flag.key);
            assert_eq!(off.variant, "off");
        }
        for (edition, channel) in [
            (Edition::Hosted, "dev"),
            (Edition::Hosted, "ci"),
            (Edition::SelfHosted, "release"),
            (Edition::SelfHosted, "main"),
        ] {
            let on = evaluate(flag, &[], &at(edition, channel));
            assert!(on.on(), "{} on {} {channel}", flag.key, edition.as_str());
            assert_eq!(on.reason, Reason::TargetingMatch, "{}", flag.key);
            assert_eq!(on.variant, "on");
        }
    }
}

#[test]
fn each_flag_turned_on_for_one_account_changes_it_for_that_account_alone() {
    let flags = Flags::default();
    for flag in registry().filter(|flag| flag.flag_type() == FlagType::Boolean) {
        let only = [rule(vec![Condition::Account("acct_alice".into())], true)];
        let alice = evaluate(flag, &only, &account("acct_alice", Edition::Hosted, "main"));
        assert!(alice.on(), "{}", flag.key);
        assert_eq!(alice.reason, Reason::TargetingMatch);
        let bob = evaluate(flag, &only, &account("acct_bob", Edition::Hosted, "main"));
        // Everyone else keeps what it ships with: off, but for a module's switch, which ships on.
        let module = crate::engine::modules::service::switches().any(|on| on.key == flag.key);
        assert_eq!(bob.on(), module, "{}", flag.key);
        assert_eq!(bob.reason, Reason::Default);
        // Nothing set: the hub answers what the code declares.
        assert_eq!(
            flags.get(flag.key, &at(Edition::Hosted, "main")),
            evaluate(flag, &[], &at(Edition::Hosted, "main"))
        );
    }
}

#[test]
fn each_flag_turned_off_by_staff_is_off_even_where_it_ships_on() {
    for flag in registry().filter(|flag| flag.flag_type() == FlagType::Boolean) {
        let off = [rule(Vec::new(), false)];
        let answer = evaluate(flag, &off, &at(Edition::Hosted, "dev"));
        assert!(!answer.on(), "{}", flag.key);
        assert_eq!(answer.reason, Reason::Static, "{}", flag.key);
        // Off for one role only: another caller keeps what the flag ships with.
        let support = [rule(vec![Condition::Role("support".into())], false)];
        let mut held = at(Edition::Hosted, "dev");
        held.roles = vec!["support".into()];
        assert!(!evaluate(flag, &support, &held).on(), "{}", flag.key);
        assert_eq!(
            evaluate(flag, &support, &at(Edition::Hosted, "dev")).on(),
            evaluate(flag, &[], &at(Edition::Hosted, "dev")).on(),
            "{}",
            flag.key
        );
    }
}

#[test]
fn the_first_rule_that_matches_decides_and_every_condition_of_it_must_hold() {
    let flag = find(crate::clients::notify::model::PUSH.key).unwrap();
    let rules = [
        rule(
            vec![
                Condition::Tenant("t-1".into()),
                Condition::Plan("pro".into()),
            ],
            true,
        ),
        rule(vec![Condition::Tenant("t-1".into())], false),
    ];
    let mut on_pro = at(Edition::Hosted, "dev");
    on_pro.tenant = Some("t-1".into());
    on_pro.plan = Some("pro".into());
    assert!(evaluate(flag, &rules, &on_pro).on());
    let mut on_free = on_pro.clone();
    on_free.plan = Some("free".into());
    let answer = evaluate(flag, &rules, &on_free);
    assert!(!answer.on());
    assert_eq!(answer.reason, Reason::TargetingMatch);
    // Neither matches another space: the declared rules decide (on, in a development build).
    let mut other = on_pro.clone();
    other.tenant = Some("t-2".into());
    assert!(evaluate(flag, &rules, &other).on());
    // The host and the edition are conditions too.
    let hub_only = [rule(
        vec![Condition::Host(crate::ops::flags::model::Host::Hub)],
        true,
    )];
    let mut by_hub = at(Edition::Hosted, "main");
    by_hub.host = Some(crate::ops::flags::model::Host::Hub);
    assert!(evaluate(flag, &hub_only, &by_hub).on());
    assert!(!evaluate(flag, &hub_only, &at(Edition::Hosted, "main")).on());
}

#[test]
fn an_answer_that_cannot_be_made_is_the_default_with_why_never_a_failure() {
    let flags = Flags::default();
    let unknown = flags.get("nobody.declares_this", &at(Edition::Hosted, "dev"));
    assert!(!unknown.on());
    assert_eq!(unknown.reason, Reason::Error);
    assert_eq!(unknown.error_code, Some(ErrorCode::FlagNotFound));
    let flag = find(crate::clients::notify::model::PUSH.key).unwrap();
    let wrong = [Rule {
        when: Vec::new(),
        value: Value::Text("yes".into()),
    }];
    let answer = evaluate(flag, &wrong, &at(Edition::Hosted, "dev"));
    assert_eq!(answer.value, Value::Bool(false));
    assert_eq!(answer.reason, Reason::Error);
    assert_eq!(answer.error_code, Some(ErrorCode::TypeMismatch));
}

#[test]
fn a_string_flag_answers_its_word_as_its_variant() {
    const WORDS: Flag = Flag {
        key: "test.words",
        kind: Kind::Ops,
        default: Fixed::Text("plain"),
        rules: &[],
        label: "A word.",
        off: "Off.",
        ui: false,
        values: &["plain", "bold"],
        home: None,
    };
    let plain = evaluate(&WORDS, &[], &at(Edition::Hosted, "main"));
    assert_eq!(
        (plain.value.clone(), plain.variant.as_str(), plain.reason),
        (Value::Text("plain".into()), "plain", Reason::Default)
    );
    let set = [Rule {
        when: Vec::new(),
        value: Value::Text("bold".into()),
    }];
    assert_eq!(
        evaluate(&WORDS, &set, &at(Edition::Hosted, "main")).variant,
        "bold"
    );
    assert!(invalid(&WORDS, &[rule(Vec::new(), true)]).is_some());
}

#[test]
fn the_rules_a_change_holds_are_held_to_the_flags_type_and_bounds() {
    let flag = find(crate::clients::notify::model::PUSH.key).unwrap();
    assert_eq!(invalid(flag, &[]), None);
    assert_eq!(invalid(flag, &[rule(Vec::new(), false)]), None);
    let text = [Rule {
        when: Vec::new(),
        value: Value::Text("on".into()),
    }];
    assert!(invalid(flag, &text).unwrap().contains("true or false"));
    let many = vec![rule(Vec::new(), true); crate::ops::flags::model::RULES_MAX + 1];
    assert!(invalid(flag, &many).is_some());
    let blank = [rule(vec![Condition::Account("  ".into())], true)];
    assert!(invalid(flag, &blank).is_some());
    let long = [rule(
        vec![Condition::Role(
            "r".repeat(crate::ops::flags::model::WORD_MAX + 1),
        )],
        true,
    )];
    assert!(invalid(flag, &long).is_some());
    let conditions =
        vec![Condition::Plan("pro".into()); crate::ops::flags::model::CONDITIONS_MAX + 1];
    assert!(invalid(flag, &[rule(conditions, true)]).is_some());
}

#[test]
fn a_flag_of_words_is_set_to_each_of_its_words_and_to_nothing_else() {
    let sign_up = find(crate::commercial::tenancy::access::model::SIGN_UP.key).unwrap();
    for word in sign_up.values {
        let rules = [Rule {
            when: Vec::new(),
            value: Value::Text((*word).into()),
        }];
        assert_eq!(invalid(sign_up, &rules), None, "{word}");
        let answer = evaluate(sign_up, &rules, &at(Edition::Hosted, "main"));
        assert_eq!(
            (answer.variant.as_str(), answer.reason),
            (*word, Reason::Static)
        );
    }
    let stray = [Rule {
        when: Vec::new(),
        value: Value::Text("closed".into()),
    }];
    assert!(invalid(sign_up, &stray).is_some());
    let answer = evaluate(sign_up, &stray, &at(Edition::Hosted, "main"));
    assert_eq!(
        (answer.value, answer.error_code),
        (
            Value::Text("invite_only".into()),
            Some(ErrorCode::TypeMismatch)
        )
    );
    assert!(invalid(sign_up, &[rule(Vec::new(), true)]).is_some());
}
