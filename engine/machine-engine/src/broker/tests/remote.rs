//! Real native execution, permanent admission identity, and revocation enforcement.
use super::*;

fn origin() -> GrantOrigin {
    GrantOrigin {
        hub: "a".repeat(64),
        machine: "workstation".into(),
        generation: "enrollment-one".into(),
    }
}
pub(super) fn actor() -> GrantActor {
    GrantActor {
        account: "owner".into(),
        principal: "@agent:owner:builder".into(),
        client: "first-client".into(),
    }
}
pub(super) async fn prepare(broker: &Broker, input: &StartInput) -> GrantAuthority {
    let RemoteReply::Prepared {
        operation_key,
        input_sha256,
        call,
        ..
    } = broker
        .handle_remote(RemoteWireRequest {
            api_version: API_VERSION,
            remote: RemoteRequest::Prepare {
                origin: origin(),
                actor: actor(),
                level: GrantLevel::Unsandboxed,
                request: RequestBody::OperationStart(input.clone()),
            },
        })
        .await
        .unwrap()
    else {
        panic!("expected prepared operation")
    };
    let now = now_ms() as i64;
    GrantAuthority {
        binding: GrantBinding {
            origin: origin(),
            account: actor().account,
            principal: actor().principal,
            admission_id: format!("admission-{operation_key}"),
            grant_id: "approved-grant".into(),
            grant_version: 1,
            operation_key,
            input_sha256,
            effective: GrantItem {
                capability: call.capability,
                sandbox_level: call.level,
                selector: GrantSelector {
                    paths: Some(call.paths),
                    argv_prefix: Some(vec![call.argv]),
                    max_runtime_s: call.runtime_s,
                    ..Default::default()
                },
            },
            lease_sha256: None,
        },
        issued_at: now,
        expires_at: now + 30_000,
    }
}
pub(super) async fn execute(
    broker: &Broker,
    authority: &GrantAuthority,
    request: RequestBody,
) -> BridgeResult<RemoteReply> {
    broker
        .handle_remote(RemoteWireRequest {
            api_version: API_VERSION,
            remote: RemoteRequest::Execute {
                authority: authority.clone(),
                client: actor().client,
                request,
            },
        })
        .await
}
pub(super) async fn launch(
    broker: &Broker,
    authority: &GrantAuthority,
    input: &StartInput,
) -> StartOutput {
    match execute(
        broker,
        authority,
        RequestBody::OperationStart(input.clone()),
    )
    .await
    .unwrap()
    {
        RemoteReply::Executed(ResponseBody::Start(out)) => out,
        _ => panic!("expected start"),
    }
}
/// A wall-clock millisecond after `issued_at` (ms since the epoch): an issue made then is newer.
pub(super) async fn later_than(issued_at: i64) -> i64 {
    let until = Instant::now() + Duration::from_secs(5);
    loop {
        let now = now_ms() as i64;
        if now > issued_at {
            return now;
        }
        assert!(
            Instant::now() < until,
            "the wall clock did not pass {issued_at}"
        );
        sleep(Duration::from_millis(1)).await;
    }
}
/// The hub's next issue of `authority`'s admission: issued after it, living `lifetime_ms`.
/// A running process's clock is made short this way, once it runs: an admission's own clock
/// starts before its process exists, and on a loaded disk it can run out before the spawn.
pub(super) async fn next_issue(authority: &GrantAuthority, lifetime_ms: i64) -> GrantAuthority {
    let mut next = authority.clone();
    next.issued_at = later_than(authority.issued_at).await;
    next.expires_at = next.issued_at + lifetime_ms;
    next
}
/// When the operation's live authority clock runs out.
pub(super) fn live_deadline(broker: &Broker, id: &str) -> Instant {
    *broker.shared.lock().operations[id]
        .authority
        .as_ref()
        .unwrap()
        .deadline
        .borrow()
}
/// What the broker says about how the operation ended.
pub(super) fn detail(view: &OperationView) -> &str {
    view.detail.as_deref().unwrap_or_default()
}

#[tokio::test]
async fn remote_scope_and_canonical_input_are_checked_before_admission() {
    let dir = tempfile::tempdir().unwrap();
    let exe = test_executable();
    let broker = open_broker(&dir, &[&exe]);
    let input = input("remote-scope", &exe, vec![]);
    let auth = prepare(&broker, &input).await;
    let mut changed = input.clone();
    changed.args.push("unapproved".into());
    assert_eq!(
        execute(&broker, &auth, RequestBody::OperationStart(changed))
            .await
            .unwrap_err()
            .code,
        "authority_mismatch"
    );
    let mut denied = auth.clone();
    denied.binding.effective.selector.argv_prefix = Some(vec![]);
    assert_eq!(
        execute(&broker, &denied, RequestBody::OperationStart(input.clone()))
            .await
            .unwrap_err()
            .code,
        "outside_grant"
    );
    denied = auth.clone();
    denied.binding.effective.sandbox_level = GrantLevel::ReadOnly;
    assert_eq!(
        execute(&broker, &denied, RequestBody::OperationStart(input))
            .await
            .unwrap_err()
            .code,
        "sandbox_unavailable"
    );
    assert!(broker.shared.lock().operations.is_empty());
    broker.shutdown().await;
}

#[tokio::test]
async fn remote_retry_cannot_change_principal_enrollment_or_effective_scope() {
    let dir = tempfile::tempdir().unwrap();
    let exe = test_executable();
    let broker = open_broker(&dir, &[&exe]);
    let input = input("remote-retry", &exe, vec![]);
    let auth = prepare(&broker, &input).await;
    let first = launch(&broker, &auth, &input).await;
    settle(&broker, &first.operation.operation_id).await;
    assert!(launch(&broker, &auth, &input).await.replayed);
    for field in 0..4 {
        let mut changed = auth.clone();
        match field {
            0 => changed.binding.principal = "@agent:owner:other".into(),
            1 => changed.binding.origin.generation = "reenrolled".into(),
            2 => changed.binding.effective.selector.max_runtime_s = Some(99),
            _ => changed.binding.admission_id = "replacement".into(),
        }
        assert_eq!(
            execute(
                &broker,
                &changed,
                RequestBody::OperationStart(input.clone())
            )
            .await
            .unwrap_err()
            .code,
            "idempotency_conflict"
        );
    }
    assert_eq!(
        broker.start(input).unwrap_err().code,
        "idempotency_conflict"
    );
    broker.shutdown().await;
}

#[tokio::test]
async fn remote_expiry_stops_native_process_and_cannot_be_refreshed_or_retried() {
    let dir = tempfile::tempdir().unwrap();
    let gates = Gates::new(&dir, 1);
    let (exe, args) = gates.child();
    let broker = open_broker(&dir, &[&exe]);
    let mut input = input("remote-expiry", &exe, args);
    input.deadline_ms = OUTLASTS_THE_TEST_MS;
    let auth = prepare(&broker, &input).await;
    let started = launch(&broker, &auth, &input).await;
    let id = &started.operation.operation_id;
    until_printed(&broker, id, "first").await;
    let status = broker
        .handle_remote(RemoteWireRequest {
            api_version: API_VERSION,
            remote: RemoteRequest::Status {
                binding: auth.binding.clone(),
            },
        })
        .await
        .unwrap();
    assert!(
        matches!(status, RemoteReply::Status { operation_id, state: OperationState::Running, .. } if operation_id == *id)
    );
    // The process waits at its gate until the broker stops it: only the clock can end it.
    let expiring = next_issue(&auth, 1800).await;
    broker.refresh_authority(expiring.clone()).unwrap();
    let ended = settle(&broker, id).await;
    assert!(
        matches!(ended.state, OperationState::Cancelled)
            && detail(&ended).contains("Granted execution authority expired"),
        "{ended:?}"
    );
    assert!(!output_text(&broker, id).contains("second"));
    let status = broker
        .handle_remote(RemoteWireRequest {
            api_version: API_VERSION,
            remote: RemoteRequest::Status {
                binding: auth.binding.clone(),
            },
        })
        .await
        .unwrap();
    let encoded = serde_json::to_value(&status).unwrap();
    assert!(
        matches!(status, RemoteReply::Status { operation_id, state: OperationState::Cancelled, .. } if operation_id == *id)
    );
    assert_eq!(
        encoded["value"].as_object().unwrap().len(),
        3,
        "only lifecycle evidence, no command or output"
    );
    let mut foreign = auth.binding.clone();
    foreign.principal = "@agent:owner:someone-else".into();
    assert_eq!(
        broker
            .handle_remote(RemoteWireRequest {
                api_version: API_VERSION,
                remote: RemoteRequest::Status { binding: foreign },
            })
            .await
            .unwrap_err()
            .code,
        "authority_mismatch"
    );
    assert_eq!(
        broker.refresh_authority(expiring.clone()).unwrap_err().code,
        "authority_expired"
    );
    assert_eq!(
        execute(&broker, &expiring, RequestBody::OperationStart(input))
            .await
            .unwrap_err()
            .code,
        "authority_expired"
    );
    broker.shutdown().await;
}

#[tokio::test]
async fn remote_interruption_stops_native_process_and_floor_survives_restart() {
    let dir = tempfile::tempdir().unwrap();
    let gates = Gates::new(&dir, 1);
    let (exe, args) = gates.child();
    let broker = open_broker(&dir, &[&exe]);
    let mut input = input("remote-revoke", &exe, args);
    input.deadline_ms = OUTLASTS_THE_TEST_MS;
    let auth = prepare(&broker, &input).await;
    let started = launch(&broker, &auth, &input).await;
    let id = &started.operation.operation_id;
    until_printed(&broker, id, "first").await;
    let notice = GrantInterruption {
        origin: origin(),
        grant_id: auth.binding.grant_id.clone(),
        minimum_version: 2,
    };
    assert!(matches!(
        broker.interrupt_authority(notice.clone()).unwrap(),
        RemoteReply::Interrupted { count: 1 }
    ));
    // The process waits at its gate until the broker stops it.
    let ended = settle(&broker, id).await;
    assert!(
        matches!(ended.state, OperationState::Cancelled)
            && detail(&ended).contains("Granted execution authority was interrupted"),
        "{ended:?}"
    );
    assert!(!output_text(&broker, id).contains("second"));
    let config = broker.shared.config.clone();
    broker.shutdown().await;
    drop(broker);
    #[cfg(windows)]
    let state = dir.path().join("state");
    #[cfg(unix)]
    let state = dir.path().to_path_buf();
    let broker = Broker::open(config, &state).unwrap();
    let mut older = notice;
    older.minimum_version = 1;
    broker.interrupt_authority(older).unwrap();
    assert_eq!(
        execute(&broker, &auth, RequestBody::OperationStart(input))
            .await
            .unwrap_err()
            .code,
        "authority_revoked"
    );
    broker.shutdown().await;
}

#[tokio::test]
async fn remote_delayed_interruption_does_not_stop_new_grant_version() {
    let dir = tempfile::tempdir().unwrap();
    let gates = Gates::new(&dir, 1);
    let (exe, args) = gates.child();
    let broker = open_broker(&dir, &[&exe]);
    let mut input = input("remote-resumed-version", &exe, args);
    input.deadline_ms = OUTLASTS_THE_TEST_MS;
    let mut auth = prepare(&broker, &input).await;
    auth.binding.grant_version = 2;
    let started = launch(&broker, &auth, &input).await;
    let id = &started.operation.operation_id;
    until_printed(&broker, id, "first").await;
    assert!(matches!(
        broker
            .interrupt_authority(GrantInterruption {
                origin: origin(),
                grant_id: auth.binding.grant_id.clone(),
                minimum_version: 2
            })
            .unwrap(),
        RemoteReply::Interrupted { count: 0 }
    ));
    // Let past its gate after the interruption, the process runs to its own end.
    gates.open(0);
    let ended = settle(&broker, id).await;
    assert!(
        matches!(ended.state, OperationState::Succeeded),
        "{ended:?}"
    );
    assert!(output_text(&broker, id).contains("second"));
    broker.shutdown().await;
}

#[tokio::test]
async fn remote_read_and_cancel_cannot_borrow_another_admission() {
    let dir = tempfile::tempdir().unwrap();
    let exe = test_executable();
    let broker = open_broker(&dir, &[&exe]);
    let input = input("remote-owner", &exe, vec![]);
    let auth = prepare(&broker, &input).await;
    let started = launch(&broker, &auth, &input).await;
    settle(&broker, &started.operation.operation_id).await;
    let mut stranger = auth.clone();
    stranger.binding.principal = "@agent:owner:other".into();
    stranger.binding.operation_key = "other-key".into();
    stranger.binding.admission_id = "other-admission".into();
    for request in [
        RequestBody::OperationGet(GetInput {
            operation_id: started.operation.operation_id.clone(),
            caller: None,
        }),
        RequestBody::OperationCancel(GetInput {
            operation_id: started.operation.operation_id.clone(),
            caller: None,
        }),
    ] {
        let result = if matches!(&request, RequestBody::OperationCancel(_)) {
            broker
                .handle_remote(RemoteWireRequest {
                    api_version: API_VERSION,
                    remote: RemoteRequest::Control {
                        control: GrantControl {
                            binding: stranger.binding.clone(),
                            action: ProcessControl::Cancel,
                            issued_at: stranger.issued_at,
                            expires_at: stranger.expires_at,
                        },
                        client: actor().client,
                        request,
                    },
                })
                .await
        } else {
            execute(&broker, &stranger, request).await
        };
        assert_eq!(result.unwrap_err().code, "authority_mismatch");
    }
    broker.shutdown().await;
}

#[tokio::test]
async fn remote_refresh_extends_live_clock_but_same_issue_cannot_extend_or_change_it() {
    let dir = tempfile::tempdir().unwrap();
    let gates = Gates::new(&dir, 1);
    let (exe, args) = gates.child();
    let broker = open_broker(&dir, &[&exe]);
    let mut input = input("remote-refresh", &exe, args);
    input.deadline_ms = OUTLASTS_THE_TEST_MS;
    let auth = prepare(&broker, &input).await;
    let started = launch(&broker, &auth, &input).await;
    let id = &started.operation.operation_id;
    until_printed(&broker, id, "first").await;
    let admitted = live_deadline(&broker, id);
    broker.refresh_authority(auth.clone()).unwrap();
    assert_eq!(admitted, live_deadline(&broker, id), "the same issue");
    // A short clock for the running process, so the test can outlive it.
    let short = next_issue(&auth, 1800).await;
    broker.refresh_authority(short.clone()).unwrap();
    let before = live_deadline(&broker, id);
    let mut invalid = short.clone();
    invalid.expires_at += 1;
    assert_eq!(
        broker.refresh_authority(invalid).unwrap_err().code,
        "authority_stale"
    );
    assert_eq!(before, live_deadline(&broker, id), "the same issue, longer");
    // A newer issue extends it.
    let longer = next_issue(&short, 10_000).await;
    broker.refresh_authority(longer).unwrap();
    assert!(live_deadline(&broker, id) > before);
    // Proving the short clock no longer governs: past its end the process still runs.
    tokio::time::sleep_until(before).await;
    let view = broker.get(id, None).unwrap();
    assert!(
        matches!(view.state, OperationState::Running) && !view.cancellation_requested,
        "{view:?}"
    );
    gates.open(0);
    let ended = settle(&broker, id).await;
    assert!(
        matches!(ended.state, OperationState::Succeeded),
        "{ended:?}"
    );
    broker.shutdown().await;
}
