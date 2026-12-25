//! A token holds what the person let its app do, over MCP as an AI client meets it: `tools/list`
//! shows only the tools its scopes allow, a call outside them is refused with `scope_missing`
//! and where to turn it on, and `whoami` says what it has and what it is missing. On the test
//! Postgres (`DEVAGOTCHI_TEST_POSTGRES_URL`; CI sets it).

use serde_json::{Value, json};

use super::consent::connect_with;
use crate::commercial::tenancy::tests::tenants::{Hosted, Person, hosted_with};
use crate::identity::model::{Needs, Scope, TOOLS};

async fn listed(hub: &Hosted, person: &mut Person) -> Vec<String> {
    let list = hub.mcp(person, "tools/list", json!({})).await;
    list["tools"]
        .as_array()
        .unwrap_or_else(|| panic!("{list}"))
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().to_string())
        .collect()
}

fn file_tools() -> Vec<&'static str> {
    TOOLS
        .iter()
        .filter(|(_, needs)| *needs == Needs::Switch(Scope::MachinesFiles))
        .map(|(name, _)| *name)
        .collect()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_token_without_files_sees_no_file_tool_and_is_refused_one_with_where_to_turn_it_on() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let on = [
        Scope::MachinesRun,
        Scope::MachinesManage,
        Scope::Agenticff,
        Scope::Approvals,
    ];
    let (mut person, scope) = connect_with(&hub, "Claude", "mcp offline_access", &on).await;
    assert_eq!(
        scope, "machines.run machines.manage agenticff approvals offline_access",
        "the token says what the person left on"
    );
    let names = listed(&hub, &mut person).await;
    for tool in file_tools() {
        assert!(!names.iter().any(|name| name == tool), "{tool} is listed");
    }
    for tool in ["run", "board_list", "approval_request", "whoami"] {
        assert!(
            names.iter().any(|name| name == tool),
            "{tool} is not listed"
        );
    }
    let answer = hub
        .mcp(
            &mut person,
            "tools/call",
            json!({ "name": "read_file", "arguments": { "machine": "wi1", "path": "notes.txt" } }),
        )
        .await;
    assert_eq!(answer["isError"], true, "{answer}");
    let refusal = &devagotchi_mcp::outputs::payload_of(&answer);
    assert_eq!(refusal["code"], "scope_missing", "{answer}");
    assert_eq!(
        refusal["message"],
        "This app was not allowed to read and change files on your machines."
    );
    assert_eq!(refusal["next"], format!("{}/apps", hub.url));
    let whoami: Value =
        devagotchi_mcp::outputs::payload_of(&hub.call(&mut person, "whoami", json!({})).await);
    assert_eq!(
        whoami["scopes"],
        json!(["machines.run", "machines.manage", "agenticff", "approvals"])
    );
    assert_eq!(whoami["scopes_missing"], json!(["machines.files"]));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_client_asking_for_mcp_gets_all_five_and_every_tool() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let mut person = hub.first_connect("Codex").await;
    let names = listed(&hub, &mut person).await;
    let served = crate::clients::mcp::tool_names();
    for tool in &served {
        let hidden_offer = crate::site::offers::TOOLS.contains(&tool.as_str());
        assert!(
            hidden_offer || names.contains(tool),
            "{tool} is not listed for an app with every scope"
        );
    }
    let whoami: Value =
        devagotchi_mcp::outputs::payload_of(&hub.call(&mut person, "whoami", json!({})).await);
    assert_eq!(
        whoami["scopes"],
        json!(Scope::ALL.map(|scope| scope.as_str()))
    );
    assert_eq!(whoami["scopes_missing"], json!([]));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_app_with_every_switch_off_still_says_who_it_is_and_what_it_is_missing() {
    let hub = or_skip!(hosted_with(None, |_, _| json!({})));
    let (mut person, scope) = connect_with(&hub, "Cursor", "mcp", &[]).await;
    assert_eq!(
        scope, "",
        "no scope held, and no refresh token was asked for"
    );
    let names = listed(&hub, &mut person).await;
    assert!(names.iter().any(|name| name == "whoami"));
    assert!(!names.iter().any(|name| name == "run"));
    let whoami: Value =
        devagotchi_mcp::outputs::payload_of(&hub.call(&mut person, "whoami", json!({})).await);
    assert_eq!(whoami["scopes"], json!([]));
    assert_eq!(
        whoami["scopes_missing"],
        json!(Scope::ALL.map(|scope| scope.as_str()))
    );
}
