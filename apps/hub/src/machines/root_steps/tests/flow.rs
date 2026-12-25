//! The flow a person sees: asked, approved with a passkey, run once, and asked again for the
//! next run.

use super::*;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_root_step_is_asked_approved_with_a_passkey_and_run_once() {
    let Some(mut world) = world(true).await else {
        return;
    };
    let seen = world.machine(Helper::Real).await;
    let mut ai = world.ai().await;
    let command = "echo restarted";

    // Asked: nothing runs; the step waits for its person, with its page.
    let answer = world.hub.call(&mut ai, "run", ask(command)).await;
    let (code, message) = refusal(&answer);
    assert_eq!(code, "approval_pending", "{answer}");
    assert!(message.contains(&format!("{PAGE}/rs_")), "{message}");
    let id = step_of(&message);

    // The same call again is the same step, not a second one.
    let answer = world.hub.call(&mut ai, "run", ask(command)).await;
    assert_eq!(step_of(&refusal(&answer).1), id);

    // The page shows the exact command, the machine and both choices.
    let page = world
        .browser(reqwest::Method::GET, &format!("{PAGE}/{id}"))
        .send()
        .await
        .unwrap();
    assert_eq!(page.status(), 200);
    let html = page.text().await.unwrap();
    for shown in [
        command,
        MACHINE,
        "id=\"passkey-confirm\"",
        "id=\"deny\"",
        "/bin/sh",
    ] {
        assert!(html.contains(shown), "{shown} in {html}");
    }

    // Approved with the phone's passkey.
    let (status, done) = world.approve(&id).await;
    assert_eq!(status, 200, "{done}");
    assert_eq!(done["next"], format!("{PAGE}/{id}"));

    // The next call carries the signed step to the machine, whose helper checks it and runs it.
    let answer = world.hub.call(&mut ai, "run", ask(command)).await;
    let ran = devagotchi_mcp::outputs::payload_of(&answer);
    assert_eq!(ran["operation_id"], id.as_str(), "{answer}");
    #[cfg(unix)]
    {
        assert_eq!(ran["state"], "succeeded", "{answer}");
        assert_eq!(ran["output"], "restarted\n");
        assert_eq!(ran["exit_code"], 0);
    }
    #[cfg(not(unix))]
    {
        // The helper believed the step; Windows runs no root steps.
        assert_eq!(ran["state"], "failed", "{answer}");
        assert!(ran["output"].as_str().unwrap().contains("Linux and macOS"));
    }
    let carried = seen
        .lock()
        .unwrap()
        .iter()
        .filter(|r| matches!(r, RemoteRequest::RootStep { .. }))
        .count();
    assert_eq!(carried, 1);

    // Done: the page says so, and another run is another approval.
    let html = world
        .browser(reqwest::Method::GET, &format!("{PAGE}/{id}"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(html.contains("It ran"), "{html}");
    assert!(!html.contains("passkey-confirm"));
    let answer = world.hub.call(&mut ai, "run", ask(command)).await;
    let (code, message) = refusal(&answer);
    assert_eq!(code, "approval_pending");
    assert_ne!(step_of(&message), id);

    assert_eq!(
        world.events().await,
        [
            "root_step.requested",
            "root_step.approved",
            "root_step.ran",
            "root_step.requested"
        ]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_denied_step_never_reaches_the_machine() {
    let Some(world) = world(true).await else {
        return;
    };
    let seen = world.machine(Helper::Real).await;
    let mut ai = world.ai().await;
    let answer = world.hub.call(&mut ai, "run", ask("rm -rf /srv/old")).await;
    let id = step_of(&refusal(&answer).1);
    let denied = world
        .browser(reqwest::Method::POST, &format!("{PAGE}/{id}/deny"))
        .send()
        .await
        .unwrap();
    assert!(denied.status().is_success() || denied.status().is_redirection());
    let html = world
        .browser(reqwest::Method::GET, &format!("{PAGE}/{id}"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(html.contains("Denied"), "{html}");
    let answer = world.hub.call(&mut ai, "run", ask("rm -rf /srv/old")).await;
    // The same call after a denial asks again: a new step, never the denied one.
    let (code, message) = refusal(&answer);
    assert_eq!(code, "approval_pending");
    assert_ne!(step_of(&message), id);
    assert!(
        !seen
            .lock()
            .unwrap()
            .iter()
            .any(|r| matches!(r, RemoteRequest::RootStep { .. }))
    );
    assert_eq!(
        world.events().await,
        [
            "root_step.requested",
            "root_step.denied",
            "root_step.requested"
        ]
    );
}

/// The key page gives what the installer pins: the hub as a step names it and its key.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_key_page_says_what_a_helper_pins() {
    let Some(world) = world(false).await else {
        return;
    };
    let key: Value = world
        .hub
        .http
        .get(format!("{}{PAGE}/key", world.hub.url))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(key["url"], world.hub.url.as_str());
    assert_eq!(key["hub"], super::super::model::hub_origin(&world.hub.url));
    let facts = world.steps().await.facts();
    assert_eq!(key["key_sha256"], facts.key_sha256.as_str());
    assert_eq!(key["hub"], facts.hub.as_str());
}
