//! What a connected AI app may do (`identity::model`, `identity::service`): every hub tool has
//! one row in the map, a client asking for `mcp` gets all five scopes, the person's switches
//! narrow and never widen, an unknown scope is refused, and a call outside the scopes is
//! refused with where to turn it on. None of these needs a store.

use std::collections::BTreeMap;

use crate::identity::model::{self, NEVER, Needs, Scope, TOOLS, WORDS};
use crate::identity::service::Scopes;
use crate::identity::web::consent;

#[test]
fn every_hub_tool_has_one_row_and_every_row_is_a_hub_tool() {
    let served = crate::clients::mcp::tool_names();
    assert!(served.len() > 30, "{served:?}");
    for tool in &served {
        let rows = TOOLS.iter().filter(|(name, _)| name == tool).count();
        assert_eq!(
            rows, 1,
            "{tool} has {rows} rows in identity::model::TOOLS: give it exactly one (a scope, or Always)"
        );
    }
    for (name, _) in TOOLS {
        assert!(
            served.iter().any(|tool| tool == name),
            "identity::model::TOOLS names {name}, which the hub does not serve"
        );
    }
}

/// The spec's always-granted tools need nothing; every scope opens at least one tool.
#[test]
fn the_always_granted_tools_need_no_switch_and_every_switch_opens_a_tool() {
    for tool in [
        "whoami",
        "machines",
        "machines_list",
        "workflow_start",
        "offers",
    ] {
        assert_eq!(model::needs(tool), Some(Needs::Always), "{tool}");
    }
    for scope in Scope::ALL {
        assert!(
            TOOLS
                .iter()
                .any(|(_, needs)| *needs == Needs::Switch(scope)),
            "{} opens no tool",
            scope.as_str()
        );
    }
    assert_eq!(model::needs("no_such_tool"), None);
}

#[test]
fn every_scope_has_its_words_in_the_switches_order() {
    assert_eq!(WORDS.len(), Scope::ALL.len());
    for (words, scope) in WORDS.iter().zip(Scope::ALL) {
        assert_eq!(words.scope, scope);
        assert_eq!(scope.words(), words);
        for text in [words.label, words.tip, words.refused] {
            assert!(!text.trim().is_empty(), "{}", scope.as_str());
        }
        assert_eq!(Scope::parse(scope.as_str()), Some(scope));
        assert_eq!(
            serde_json::to_value(scope).unwrap(),
            serde_json::json!(scope.as_str()),
            "the wire name is the one `scope` carries"
        );
    }
    assert_eq!(NEVER.len(), 3);
}

#[test]
fn scopes_supported_lists_the_five_and_offline_access() {
    assert_eq!(
        model::supported(),
        [
            "machines.run",
            "machines.files",
            "machines.manage",
            "agenticff",
            "approvals",
            "offline_access"
        ]
    );
}

#[test]
fn a_client_asking_for_mcp_or_for_nothing_gets_all_five() {
    for asked in [
        Some("mcp offline_access"),
        Some("mcp"),
        Some("offline_access"),
        Some(""),
        None,
    ] {
        let scopes = Scopes::asked(asked);
        assert!(scopes.is_all(), "{asked:?}");
        assert!(scopes.missing().is_empty());
    }
    assert_eq!(
        Scopes::asked(Some("mcp offline_access")).claim(),
        "machines.run machines.files machines.manage agenticff approvals offline_access"
    );
    assert_eq!(
        Scopes::asked(Some("mcp")).claim(),
        "machines.run machines.files machines.manage agenticff approvals",
        "a refresh token only when it was asked for"
    );
}

#[test]
fn a_client_naming_scopes_gets_those_in_order() {
    let scopes = Scopes::asked(Some("approvals machines.files approvals"));
    assert_eq!(scopes.list(), [Scope::MachinesFiles, Scope::Approvals]);
    assert_eq!(scopes.claim(), "machines.files approvals");
    assert_eq!(
        scopes.missing(),
        [Scope::MachinesRun, Scope::MachinesManage, Scope::Agenticff]
    );
}

#[test]
fn a_scope_the_hub_does_not_know_is_left_out_never_fatal() {
    // Clients send standard scopes beside the hub's own; the server may grant less (RFC 6749 §3.3).
    assert_eq!(
        Scopes::asked(Some("mcp profile")),
        Scopes::asked(Some("mcp"))
    );
    assert_eq!(
        Scopes::asked(Some("openid machines.files")),
        Scopes::asked(Some("machines.files"))
    );
}

#[test]
fn every_switch_on_is_the_form_a_person_who_changes_nothing_sends() {
    let mut expected = vec![(consent::SHOWN.to_string(), "1".to_string())];
    expected.extend(
        Scope::ALL
            .iter()
            .map(|scope| (consent::field(*scope), "on".to_string())),
    );
    let all_on: Vec<(String, String)> = consent::ALL_ON
        .iter()
        .map(|(name, value)| (name.to_string(), value.to_string()))
        .collect();
    assert_eq!(all_on, expected);
}

#[test]
fn the_switches_narrow_what_was_asked_and_never_widen_it() {
    let asked = Scopes::asked(Some("machines.files approvals offline_access"));
    let narrowed = asked.narrowed(&[Scope::MachinesFiles, Scope::MachinesRun]);
    assert_eq!(narrowed.list(), [Scope::MachinesFiles]);
    assert_eq!(narrowed.claim(), "machines.files offline_access");
    assert!(asked.narrowed(&[]).list().is_empty());
}

#[test]
fn a_stored_mcp_claim_holds_all_five_and_a_stored_claim_holds_what_it_names() {
    assert!(Scopes::held("mcp offline_access").is_all());
    assert!(Scopes::held("mcp").is_all());
    let held = Scopes::held("machines.run approvals offline_access");
    assert_eq!(held.list(), [Scope::MachinesRun, Scope::Approvals]);
    assert!(Scopes::held("").list().is_empty());
}

#[test]
fn a_token_without_files_is_refused_every_file_tool_with_where_to_turn_it_on() {
    let scopes = Scopes::asked(Some("mcp")).narrowed(&[Scope::MachinesRun, Scope::Agenticff]);
    for (tool, needs) in TOOLS {
        if *needs == Needs::Switch(Scope::MachinesFiles) {
            assert!(!scopes.allows(tool), "{tool}");
            let refusal = scopes.refusal(tool, "https://hub.test/").unwrap();
            assert_eq!(refusal.code, "scope_missing");
            assert_eq!(
                refusal.message,
                "This app was not allowed to read and change files on your machines."
            );
            assert_eq!(refusal.next, "https://hub.test/apps");
        }
    }
    assert!(scopes.allows("run") && scopes.allows("board_list"));
    assert!(
        scopes.allows("whoami"),
        "it can always say what it is missing"
    );
    assert_eq!(scopes.refusal("run", "https://hub.test"), None);
    assert!(
        !scopes.allows("no_such_tool"),
        "a tool with no row fits no token"
    );
}

#[test]
fn the_approval_forms_switches_narrow_and_a_form_without_them_grants_nothing() {
    let asked = Scopes::asked(Some("mcp offline_access"));
    let mut form = BTreeMap::new();
    assert_eq!(
        consent::chosen(&asked, &form),
        None,
        "no switches on the form: nothing"
    );
    form.insert(consent::SHOWN.to_string(), "1".to_string());
    assert!(
        consent::chosen(&asked, &form).unwrap().list().is_empty(),
        "all off"
    );
    form.insert(consent::field(Scope::Approvals), "on".to_string());
    form.insert(consent::field(Scope::MachinesRun), "on".to_string());
    assert_eq!(
        consent::chosen(&asked, &form).unwrap().list(),
        [Scope::MachinesRun, Scope::Approvals]
    );
    let only_files = Scopes::asked(Some("machines.files"));
    assert!(
        consent::chosen(&only_files, &form)
            .unwrap()
            .list()
            .is_empty(),
        "a switch on for a scope the app did not ask for grants nothing"
    );
}

/// The approval POST, as a browser sends it: the switches ride beside the form's own fields.
#[tokio::test]
async fn the_approval_form_reads_its_switches_beside_its_own_fields() {
    use axum::extract::FromRequest;
    let body = "client_id=c&redirect_uri=r&code_challenge=x&resource=m&scope=mcp&state=&decision=approve&session_hours=8&switches=1&allow.machines.run=on&allow.approvals=on";
    let request = axum::http::Request::post("/oauth/authorize")
        .header("content-type", "application/x-www-form-urlencoded")
        .body(axum::body::Body::from(body))
        .unwrap();
    let axum::Form(form) =
        axum::Form::<crate::identity::web::oauth::Decision>::from_request(request, &())
            .await
            .unwrap();
    let asked = Scopes::asked(Some("mcp"));
    assert_eq!(
        consent::chosen(&asked, &form.switches).unwrap().list(),
        [Scope::MachinesRun, Scope::Approvals]
    );
}

/// The consent JSON offers one switch per scope asked for, each on and named by the field the
/// approval form reads, its tooltip, the never-lines, and a form whose hidden fields end with
/// the one that says the switches were shown.
#[test]
fn the_approval_screen_is_offered_a_switch_per_scope_asked_for() {
    use crate::identity::consent::{Asked, answer};
    let asked = Scopes::asked(Some("machines.files approvals"));
    let request = [
        "client_id",
        "redirect_uri",
        "code_challenge",
        "resource",
        "scope",
        "state",
    ]
    .map(|name| (name, format!("{name}-value")));
    let answer = answer(Asked {
        app: "Claude",
        origin: "http://127.0.0.1:9".into(),
        account: Some("Jesse".into()),
        scopes: &asked,
        request,
        sign_in: "/auth/login?return_to=x".into(),
    });
    assert_eq!(
        answer.scopes.iter().map(|s| s.id).collect::<Vec<_>>(),
        [Scope::MachinesFiles, Scope::Approvals]
    );
    for each in &answer.scopes {
        assert!(each.on);
        assert_eq!(each.field, consent::field(each.id));
        assert_eq!(each.label, each.id.words().label);
        assert_eq!(each.tip, each.id.words().tip);
    }
    assert!(
        answer
            .never
            .iter()
            .any(|line| line.contains("never reaches another person"))
    );
    let hidden: Vec<(&str, &str)> = answer
        .form
        .hidden
        .iter()
        .map(|field| (field.name.as_str(), field.value.as_str()))
        .collect();
    assert_eq!(hidden.last(), Some(&(consent::SHOWN, "1")));
    assert_eq!(hidden[0], ("client_id", "client_id-value"));
    assert_eq!(hidden.len(), 7);
    assert_eq!(
        (answer.form.action.as_str(), answer.form.decision.as_str()),
        ("/oauth/authorize", "decision")
    );
    assert_eq!(
        (answer.form.approve.as_str(), answer.form.deny.as_str()),
        ("approve", "deny")
    );
}
