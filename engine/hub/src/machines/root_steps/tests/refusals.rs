//! What does not approve a root step, and what stops one before anyone is asked.

use super::*;
use crate::identity::accounts::Ceremony;

/// Asked, and the step's id.
async fn asked(world: &World) -> String {
    let mut ai = world.ai().await;
    let answer = world
        .hub
        .call(&mut ai, "run", ask("systemctl restart web"))
        .await;
    let (code, message) = refusal(&answer);
    assert_eq!(code, "approval_pending", "{answer}");
    step_of(&message)
}

async fn still_waiting(world: &World, id: &str) {
    let html = world
        .browser(reqwest::Method::GET, &format!("{PAGE}/{id}"))
        .send()
        .await
        .unwrap()
        .text()
        .await
        .unwrap();
    assert!(html.contains("passkey-confirm"), "still waiting: {html}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_a_passkey_answer_made_for_this_step_approves_it() {
    let Some(mut world) = world(true).await else {
        return;
    };
    world.machine(Helper::Real).await;
    let id = asked(&world).await;
    let other = {
        let mut ai = world.ai().await;
        let answer = world.hub.call(&mut ai, "run", ask("reboot")).await;
        step_of(&refusal(&answer).1)
    };

    // A sign-in's challenge, answered by the right passkey: not a confirmation.
    let sign_in = world.hub.accounts.challenge(Ceremony::SignIn, None);
    let (status, _) = world.answer(&id, &sign_in).await;
    assert_eq!(status, 400);
    // A confirmation made for another step.
    let (_, options) = world.challenge(&other).await;
    let for_other = URL_SAFE_NO_PAD
        .decode(options["challenge"].as_str().unwrap())
        .unwrap();
    let (status, _) = world.answer(&id, &for_other).await;
    assert_eq!(status, 400);
    // A confirmation for another account, made by this hub.
    let theirs = world
        .hub
        .accounts
        .confirm_challenge("acct_other", "root-step:x:y");
    let (status, _) = world.answer(&id, &theirs).await;
    assert_eq!(status, 400);
    still_waiting(&world, &id).await;

    // From another site: refused before anything is read.
    let (_, options) = world.challenge(&id).await;
    let challenge = URL_SAFE_NO_PAD
        .decode(options["challenge"].as_str().unwrap())
        .unwrap();
    let sent = world.phone.assert(&challenge);
    let elsewhere = world
        .hub
        .http
        .post(format!("{}{PAGE}/{id}/approve", world.hub.url))
        .header("cookie", &world.cookie)
        .header("origin", "https://elsewhere.example")
        .json(&json!({
            "challenge": b64(&challenge),
            "id": b64(&sent.credential_id),
            "clientDataJSON": b64(&sent.client_data_json),
            "authenticatorData": b64(&sent.authenticator_data),
            "signature": b64(&sent.signature),
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(elsewhere.status(), 403);
    still_waiting(&world, &id).await;

    // The real answer still works, once: its challenge is spent.
    let (status, done) = world.approve(&id).await;
    assert_eq!(status, 200, "{done}");
    let (status, _) = world.answer(&id, &challenge).await;
    assert_eq!(status, 409, "approved already");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn another_account_never_sees_or_decides_the_step() {
    let Some(world) = world(true).await else {
        return;
    };
    world.machine(Helper::Real).await;
    let id = asked(&world).await;
    let stranger = world
        .hub
        .accounts
        .create(
            &crate::identity::accounts::new_account_id([94; 16]),
            "Stranger",
            false,
        )
        .await
        .unwrap();
    let session = world
        .hub
        .accounts
        .open_session(&stranger.id, None)
        .await
        .unwrap();
    let as_stranger = |method: reqwest::Method, path: &str| {
        world
            .hub
            .http
            .request(method, format!("{}{path}", world.hub.url))
            .header("cookie", format!("dg_session={session}"))
            .header("origin", &world.hub.url)
    };
    let page = as_stranger(reqwest::Method::GET, &format!("{PAGE}/{id}"))
        .send()
        .await
        .unwrap();
    assert_eq!(page.status(), 404);
    let options = as_stranger(reqwest::Method::POST, &format!("{PAGE}/{id}/options"))
        .json(&json!({}))
        .send()
        .await
        .unwrap();
    assert_eq!(options.status(), 404);
    let denied = as_stranger(reqwest::Method::POST, &format!("{PAGE}/{id}/deny"))
        .send()
        .await
        .unwrap();
    assert_eq!(denied.status(), 404);
    still_waiting(&world, &id).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn nobody_is_asked_for_a_step_the_machine_would_refuse() {
    // No root helper on the machine.
    let Some(world) = world(true).await else {
        return;
    };
    world.machine(Helper::Missing).await;
    let mut ai = world.ai().await;
    let answer = world.hub.call(&mut ai, "run", ask("reboot")).await;
    assert_eq!(refusal(&answer).0, "root_helper_missing", "{answer}");

    // A helper installed for another hub.
    let Some(world) = super::world(true).await else {
        return;
    };
    let mut facts = world.steps().await.facts();
    facts.hub = "0".repeat(64);
    world.machine(Helper::Pinned(facts)).await;
    let mut ai = world.ai().await;
    let answer = world.hub.call(&mut ai, "run", ask("reboot")).await;
    assert_eq!(refusal(&answer).0, "root_helper_mismatch", "{answer}");
    assert!(world.events().await.is_empty(), "no step was asked for");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_root_step_needs_a_passkey_a_known_shell_and_an_absolute_directory() {
    let Some(world) = world(false).await else {
        return;
    };
    world.machine(Helper::Real).await;
    let mut ai = world.ai().await;
    let answer = world.hub.call(&mut ai, "run", ask("reboot")).await;
    assert_eq!(refusal(&answer).0, "passkey_required", "{answer}");

    let Some(world) = super::world(true).await else {
        return;
    };
    world.machine(Helper::Real).await;
    let mut ai = world.ai().await;
    let mut zsh = ask("reboot");
    zsh["shell"] = json!("zsh");
    let answer = world.hub.call(&mut ai, "run", zsh).await;
    assert_eq!(refusal(&answer).0, "invalid_shell", "{answer}");
    let mut relative = ask("ls");
    relative["cwd"] = json!("srv");
    let answer = world.hub.call(&mut ai, "run", relative).await;
    assert_eq!(refusal(&answer).0, "invalid_cwd", "{answer}");
    assert!(world.events().await.is_empty());
}
