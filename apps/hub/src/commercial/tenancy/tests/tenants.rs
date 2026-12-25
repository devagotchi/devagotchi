//! A hosted hub (`tenancy.mode multi`) end to end over HTTP, the whole router as it serves:
//! two people connect an AI client with nothing but a Connect press, each gets an account
//! and a tenant of their own, and then tenant A drives every MCP tool and every account page
//! with tenant B's ids. Nothing of B's is revealed to A, and nothing of B's changes.

use serde_json::{Value, json};

pub(crate) use super::hosted::*;

pub(crate) use super::schema::fill;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tenant_a_reaches_nothing_of_tenant_bs_through_any_tool_or_page() {
    isolation(or_skip!(hosted())).await;
}

async fn isolation(hub: Hosted) {
    let mut alice = hub.first_connect("Claude").await;
    let mut bob = hub.first_connect("Codex").await;

    // Each is a new account, not secured, in a tenant of its own.
    let who_a =
        devagotchi_mcp::outputs::payload_of(&hub.call(&mut alice, "whoami", json!({})).await);
    let who_b = devagotchi_mcp::outputs::payload_of(&hub.call(&mut bob, "whoami", json!({})).await);
    let (tenant_a, tenant_b) = (
        who_a["tenant"].as_str().unwrap(),
        who_b["tenant"].as_str().unwrap(),
    );
    assert!(tenant_a.starts_with("t-") && tenant_b.starts_with("t-") && tenant_a != tenant_b);
    assert_ne!(who_a["subject"], who_b["subject"]);
    assert_eq!(who_a["via"], "hub");
    assert_eq!(who_a["owner"], false);
    assert!(who_a["provisional_until"].as_u64().is_some());
    assert_eq!(
        who_a["secure_url"].as_str(),
        Some(format!("{}/account#secure", hub.url).as_str())
    );
    // Neither reaches the operator's configured machine.
    assert_eq!(who_a["brokers"], json!([]));

    // B's things: a machine that joined, a board with a ticket, an approval waiting.
    let added = hub
        .call(&mut bob, "machine_add", json!({ "name": "laptop" }))
        .await;
    let added = &devagotchi_mcp::outputs::payload_of(&added);
    assert_eq!(added["name"], "laptop", "B sees the name it gave");
    let stored = added["manual"]
        .as_str()
        .unwrap()
        .split("--device ")
        .nth(1)
        .unwrap()
        .split(' ')
        .next()
        .unwrap()
        .to_string();
    assert!(
        stored.ends_with("-laptop") && stored.starts_with('t'),
        "{stored}"
    );
    hub.enroll(&stored, added["code"].as_str().unwrap(), "bob-laptop-key")
        .await
        .unwrap();
    let bound = hub
        .call(&mut bob, "board_bind", json!({ "project": "secret-plans" }))
        .await;
    assert!(!refused(&bound), "{bound}");
    let ticket = hub
        .call(
            &mut bob,
            "board_create",
            json!({ "project": "secret-plans", "title": "BOB-PRIVATE-TICKET" }),
        )
        .await;
    let ticket_id_payload = devagotchi_mcp::outputs::payload_of(&ticket);
    let ticket_id = ticket_id_payload["id"].as_str().unwrap().to_string();
    let approval = hub
        .call(
            &mut bob,
            "approval_request",
            json!({ "project": "secret-plans", "title": "BOB-PRIVATE-APPROVAL", "what": "x" }),
        )
        .await;
    let approval_id_payload = devagotchi_mcp::outputs::payload_of(&approval);
    let approval_id = approval_id_payload["id"].as_str().unwrap().to_string();
    let b_machines =
        devagotchi_mcp::outputs::payload_of(&hub.call(&mut bob, "machines", json!({})).await);
    assert_eq!(b_machines["machines"][0]["name"], "laptop");
    let b_ticket = devagotchi_mcp::outputs::payload_of(
        &hub.call(
            &mut bob,
            "board_get",
            json!({ "project": "secret-plans", "id": ticket_id }),
        )
        .await,
    )
    .clone();

    // What must never reach A.
    let secrets = [
        who_b["subject"].as_str().unwrap().to_string(),
        tenant_b.to_string(),
        stored.clone(),
        "BOB-PRIVATE-TICKET".to_string(),
        "BOB-PRIVATE-APPROVAL".to_string(),
        "bob-laptop-key".to_string(),
    ];
    // A name A itself sent may come back in a refusal ("no broker named …"): that tells A
    // nothing it did not say.
    let leaks_beyond = |what: &str, text: &str, sent: &str| {
        for secret in secrets
            .iter()
            .filter(|secret| !sent.contains(secret.as_str()))
        {
            assert!(
                !text.contains(secret.as_str()),
                "{what} revealed {secret}: {text}"
            );
        }
    };
    let leaks = |what: &str, text: &str| leaks_beyond(what, text, "");

    // Every tool the hub serves, as A, with B's ids wherever a tool takes one: B's machine
    // by the name B knows it and by the name it is stored under. The two that make
    // something of A's own (a machine, a board) go last, so the others meet only B's.
    let listed = hub.mcp(&mut alice, "tools/list", json!({})).await;
    let tools: Vec<Value> = listed["tools"].as_array().unwrap().clone();
    assert!(tools.len() >= 30, "{} tools", tools.len());
    let making = |tool: &Value| matches!(tool["name"].as_str(), Some("board_bind" | "machine_add"));
    let ids = |broker: &str| {
        json!({
            "broker": broker, "machine": broker, "project": "secret-plans", "id": ticket_id, "ticket": ticket_id,
            "operation_id": "op-1", "path": "/etc/hostname", "paths": ["/etc/hostname"],
            "source": "/etc/hostname", "destination": "/tmp/x", "name": broker,
            "command": "id", "title": "from A", "what": "x",
        })
    };
    let mut driven = std::collections::BTreeSet::new();
    for broker in ["laptop", stored.as_str()] {
        for tool in tools.iter().filter(|tool| !making(tool)) {
            let name = tool["name"].as_str().unwrap();
            let arguments = fill(&tool["inputSchema"], &tool["inputSchema"], &ids(broker));
            let answer = hub.call(&mut alice, name, arguments.clone()).await;
            leaks_beyond(name, &answer.to_string(), &arguments.to_string());
            // `workflow_list` takes nothing: it lists the site's workflows, never anyone's.
            // `offers` and `offers_accept` name no machine, board or workflow: they read
            // and keep the caller's own tenant's yes, never another's. `connections` lists the
            // caller's own tenant's connections only (`connection_call` with B's name is
            // refused below like every other tool). `get_recent_tool_calls`, `get_usage_stats`
            // and the lexicon's tools read the caller's own audit or words, whatever it names;
            // `give_feedback` too, with the caller's own machines.
            const OWN: [&str; 9] = [
                "whoami",
                "machines",
                "workflow_list",
                "offers",
                "offers_accept",
                "connections",
                "get_recent_tool_calls",
                "get_usage_stats",
                "give_feedback",
            ];
            if !OWN.contains(&name) && !crate::engine::kernel::TOOLS.contains(&name) {
                // Every other tool names a machine, a board or a workflow of B's here:
                // refused by the tool itself, never for want of arguments it could read.
                assert!(
                    refused(&answer),
                    "{name}({arguments}) was not refused: {answer}"
                );
                assert!(
                    !answer.to_string().contains("failed to deserialize"),
                    "{name}({arguments}) never reached the tool: {answer}"
                );
            }
            driven.insert(name.to_string());
        }
        // The routed tools fail at the route, not on their arguments: B's machine is
        // unknown to A by either name.
        for (tool, arguments) in [
            ("run", json!({ "machine": broker, "command": "id" })),
            ("machine_inspect", json!({ "machine": broker })),
            (
                "read_file",
                json!({ "machine": broker, "path": "/etc/hostname" }),
            ),
        ] {
            let answer = hub.call(&mut alice, tool, arguments).await;
            assert!(
                answer.to_string().contains("unknown_broker"),
                "{tool}: {answer}"
            );
        }
        let answer = hub
            .call(
                &mut alice,
                "board_get",
                json!({ "project": "secret-plans", "id": ticket_id }),
            )
            .await;
        assert!(answer.to_string().contains("unknown_board"), "{answer}");
    }
    for tool in tools.iter().filter(|tool| making(tool)) {
        let name = tool["name"].as_str().unwrap();
        let arguments = fill(&tool["inputSchema"], &tool["inputSchema"], &ids("laptop"));
        let answer = hub.call(&mut alice, name, arguments).await;
        leaks(name, &answer.to_string());
        assert!(!refused(&answer), "A makes its own {name}: {answer}");
        driven.insert(name.to_string());
    }
    let served: std::collections::BTreeSet<String> = tools
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().to_string())
        .collect();
    assert_eq!(driven, served, "every tool was driven");
    // A's own board of the same name is A's: B's ticket is not on it.
    let answer = hub
        .call(
            &mut alice,
            "board_get",
            json!({ "project": "secret-plans", "id": ticket_id }),
        )
        .await;
    assert!(refused(&answer), "{answer}");
    leaks("board_get", &answer.to_string());
    // A's own "laptop" is A's, beside B's: names are each tenant's own.
    let a_machines =
        devagotchi_mcp::outputs::payload_of(&hub.call(&mut alice, "machines", json!({})).await);
    leaks("machines", &a_machines.to_string());
    assert_eq!(
        a_machines["machines"].as_array().unwrap().len(),
        0,
        "A's own laptop has not joined yet: {a_machines}"
    );

    // Every account page, as A in A's browser, with B's ids.
    for path in [
        "/",
        "/account",
        "/approvals",
        "/api/v1/me",
        "/device",
        "/claim",
    ] {
        let (_, page) = Hosted::text(hub.get(path, Some(&alice.cookie)).await).await;
        leaks(path, &page);
    }
    let (status, _) = Hosted::text(
        hub.form(
            "/machines/revoke",
            Some(&alice.cookie),
            &[("name", "laptop")],
        )
        .await,
    )
    .await;
    assert_ne!(status, 500);
    let (_, page) = Hosted::text(
        hub.form(
            "/machines/revoke",
            Some(&alice.cookie),
            &[("name", stored.as_str())],
        )
        .await,
    )
    .await;
    leaks_beyond("/machines/revoke", &page, &stored);
    let (_, page) = Hosted::text(
        hub.form(
            "/approvals/decide",
            Some(&alice.cookie),
            &[
                ("project", "secret-plans"),
                ("id", &approval_id),
                ("version", "1"),
                ("verdict", "approved"),
            ],
        )
        .await,
    )
    .await;
    leaks("/approvals/decide", &page);
    let me: Value = hub
        .http
        .get(format!("{}/api/v1/me", hub.url))
        .bearer_auth(&alice.token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    leaks("/api/v1/me", &me.to_string());

    // B's things are as they were.
    let device = hub.devices.get(&stored).await.unwrap().unwrap();
    assert!(device.revoked_at.is_none(), "B's machine is not revoked");
    assert_eq!(device.owner.as_deref(), who_b["subject"].as_str());
    assert_eq!(
        devagotchi_mcp::outputs::payload_of(&hub.call(&mut bob, "machines", json!({})).await),
        b_machines
    );
    assert_eq!(
        devagotchi_mcp::outputs::payload_of(
            &hub.call(
                &mut bob,
                "board_get",
                json!({ "project": "secret-plans", "id": ticket_id })
            )
            .await
        ),
        b_ticket
    );
    let waiting = hub
        .call(
            &mut bob,
            "approval_wait",
            json!({ "project": "secret-plans", "id": approval_id, "timeout_ms": 0 }),
        )
        .await;
    assert_eq!(
        devagotchi_mcp::outputs::payload_of(&waiting)["status"],
        "pending",
        "{waiting}"
    );

    // Each tenant's chain is whole and holds its own steps only.
    for (tenant, account) in [(tenant_a, &who_a["subject"]), (tenant_b, &who_b["subject"])] {
        assert!(hub.accounts.chain_intact(tenant).await.unwrap());
        for event in hub.accounts.events(tenant, 100).await.unwrap() {
            assert!(
                event.actor == "hub" || json!(event.actor) == *account,
                "{event:?}"
            );
        }
    }
}
