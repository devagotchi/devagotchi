//! What the helper believes, and that a step runs once. The runs use `/bin/sh` as the account
//! running the tests: what root adds is only who the child runs as.

use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use ed25519_dalek::{Signer, SigningKey};

use super::*;

fn key() -> SigningKey {
    SigningKey::from_bytes(&[7; 32])
}

fn config(state: &Path) -> HelperConfig {
    HelperConfig {
        hub_url: "https://hub.example".into(),
        hub_key: BASE64.encode(key().verifying_key().as_bytes()),
        machine: "web-1".into(),
        peer_uid: 0,
        peer_gid: 0,
        socket: "/run/test.sock".into(),
        state: state.display().to_string(),
    }
}

/// A fresh step id per call.
fn id() -> String {
    static NEXT: AtomicU32 = AtomicU32::new(1);
    format!("rs_{:032x}", NEXT.fetch_add(1, Ordering::Relaxed))
}

fn step(argv: &[&str], cwd: &Path) -> RootStep {
    let now = now_ms();
    RootStep {
        format: ROOT_STEP_FORMAT,
        id: id(),
        hub: config(cwd).hub(),
        machine: "web-1".into(),
        generation: "g1".into(),
        account: "acct_1".into(),
        client: "test".into(),
        argv: argv.iter().map(|a| a.to_string()).collect(),
        cwd: cwd.display().to_string(),
        timeout_ms: 30_000,
        approved_at: now,
        startable_until: now + ROOT_STEP_STARTABLE_MS,
    }
}

fn sign_with(step: &RootStep, key: &SigningKey) -> SignedRootStep {
    let statement = serde_json::to_string(step).unwrap();
    let signature = key.sign(&root_step_signing_message(&statement));
    SignedRootStep {
        statement,
        signature: BASE64.encode(signature.to_bytes()),
    }
}

fn sign(step: &RootStep) -> SignedRootStep {
    sign_with(step, &key())
}

fn check(signed: &SignedRootStep) -> BridgeResult<RootStep> {
    let config = config(Path::new("/"));
    check::verify(signed, &config.key().unwrap(), &config.hub(), "web-1")
}

#[test]
fn only_the_pinned_hubs_signature_for_this_machine_is_believed() {
    let good = step(&["/bin/true"], Path::new("/"));
    assert_eq!(check(&sign(&good)).unwrap(), good);
    // The statement changed after it was signed.
    let mut changed = sign(&good);
    changed.statement = changed.statement.replace("/bin/true", "/bin/rm");
    assert_eq!(check(&changed).unwrap_err().code, "invalid_signature");
    // Another key.
    let other = SigningKey::from_bytes(&[8; 32]);
    assert_eq!(
        check(&sign_with(&good, &other)).unwrap_err().code,
        "invalid_signature"
    );
    // No signature at all, or a garbled one.
    let mut garbled = sign(&good);
    garbled.signature = "not base64!".into();
    assert_eq!(check(&garbled).unwrap_err().code, "invalid_signature");
    // Signed, for another hub or another machine.
    let mut elsewhere = good.clone();
    elsewhere.hub = "1".repeat(64);
    assert_eq!(check(&sign(&elsewhere)).unwrap_err().code, "wrong_hub");
    let mut other_machine = good.clone();
    other_machine.machine = "db-1".into();
    assert_eq!(
        check(&sign(&other_machine)).unwrap_err().code,
        "wrong_machine"
    );
    // Signed, and breaking the statement's own rules.
    let mut relative = good.clone();
    relative.argv = vec!["true".into()];
    assert_eq!(
        check(&sign(&relative)).unwrap_err().code,
        "invalid_root_step"
    );
    let mut prefixless = sign(&good);
    prefixless.signature = BASE64.encode(key().sign(prefixless.statement.as_bytes()).to_bytes());
    assert_eq!(check(&prefixless).unwrap_err().code, "invalid_signature");
}

#[cfg(unix)]
mod runs {
    use super::*;

    fn lines(path: &Path) -> usize {
        std::fs::read_to_string(path)
            .map(|t| t.lines().count())
            .unwrap_or(0)
    }

    #[tokio::test]
    async fn a_step_runs_once_and_answers_the_same_after() {
        let dir = tempfile::tempdir().unwrap();
        let count = dir.path().join("count");
        let script = format!("echo ran >> {}; echo hello; echo err >&2", count.display());
        let signed = sign(&step(&["/bin/sh", "-c", &script], dir.path()));
        let state_dir = dir.path().join("state");
        let steps = Steps::open(&config(&state_dir)).unwrap();
        let first = steps.run(&signed, 30_000).await.unwrap();
        assert!(
            matches!(first.state, OperationState::Succeeded),
            "{first:?}"
        );
        assert_eq!(first.output, "hello\nerr\n");
        assert_eq!(first.exit_code, Some(0));
        let again = steps.run(&signed, 30_000).await.unwrap();
        assert_eq!(again.output, first.output);
        // After a restart, from its record.
        drop(steps);
        let steps = Steps::open(&config(&state_dir)).unwrap();
        let after = steps.run(&signed, 30_000).await.unwrap();
        assert!(matches!(after.state, OperationState::Succeeded));
        assert_eq!(lines(&count), 1, "the step ran once");
    }

    #[tokio::test]
    async fn a_failing_step_says_how() {
        let dir = tempfile::tempdir().unwrap();
        let steps = Steps::open(&config(&dir.path().join("state"))).unwrap();
        let failed = steps
            .run(
                &sign(&step(&["/bin/sh", "-c", "echo no; exit 3"], dir.path())),
                30_000,
            )
            .await
            .unwrap();
        assert!(matches!(failed.state, OperationState::Failed));
        assert_eq!(
            (failed.exit_code, failed.output.as_str()),
            (Some(3), "no\n")
        );
        let missing = steps
            .run(&sign(&step(&["/no/such/program"], dir.path())), 30_000)
            .await
            .unwrap();
        assert!(matches!(missing.state, OperationState::Failed));
        assert!(
            missing.output.starts_with("could not start"),
            "{}",
            missing.output
        );
    }

    #[tokio::test]
    async fn a_running_step_is_waited_for_not_started_again() {
        let dir = tempfile::tempdir().unwrap();
        let count = dir.path().join("count");
        let script = format!("echo ran >> {}; sleep 1; echo done", count.display());
        let signed = sign(&step(&["/bin/sh", "-c", &script], dir.path()));
        let steps = Steps::open(&config(&dir.path().join("state"))).unwrap();
        let running = steps.run(&signed, 0).await.unwrap();
        assert!(
            matches!(running.state, OperationState::Running),
            "{running:?}"
        );
        let done = steps.run(&signed, 10_000).await.unwrap();
        assert!(matches!(done.state, OperationState::Succeeded), "{done:?}");
        assert_eq!(done.output, "done\n");
        assert_eq!(lines(&count), 1);
    }

    #[tokio::test]
    async fn an_old_or_future_approval_never_starts() {
        let dir = tempfile::tempdir().unwrap();
        let count = dir.path().join("count");
        let script = format!("echo ran >> {}", count.display());
        let steps = Steps::open(&config(&dir.path().join("state"))).unwrap();
        let mut old = step(&["/bin/sh", "-c", &script], dir.path());
        old.approved_at -= 2 * ROOT_STEP_STARTABLE_MS;
        old.startable_until -= 2 * ROOT_STEP_STARTABLE_MS;
        assert_eq!(
            steps.run(&sign(&old), 1000).await.unwrap_err().code,
            "step_expired"
        );
        let mut future = step(&["/bin/sh", "-c", &script], dir.path());
        future.approved_at += 10 * 60_000;
        future.startable_until += 10 * 60_000;
        assert_eq!(
            steps.run(&sign(&future), 1000).await.unwrap_err().code,
            "step_from_the_future"
        );
        assert_eq!(lines(&count), 0);
    }

    #[tokio::test]
    async fn a_step_running_when_the_helper_stopped_is_unknown_and_never_runs() {
        let dir = tempfile::tempdir().unwrap();
        let count = dir.path().join("count");
        let script = format!("echo ran >> {}", count.display());
        let step = step(&["/bin/sh", "-c", &script], dir.path());
        let state_dir = dir.path().join("state");
        let journal_dir = state_dir.join("steps");
        journal::open(&journal_dir).unwrap();
        journal::create(
            &journal_dir,
            &Record {
                step: step.clone(),
                started_at: now_ms(),
                ended_at: None,
                state: super::super::state(
                    &step.id,
                    OperationState::Running,
                    None,
                    String::new(),
                    false,
                    0,
                ),
            },
        )
        .unwrap();
        let steps = Steps::open(&config(&state_dir)).unwrap();
        let answer = steps.run(&sign(&step), 1000).await.unwrap();
        assert!(
            matches!(answer.state, OperationState::Unknown),
            "{answer:?}"
        );
        assert_eq!(lines(&count), 0);
    }
}
