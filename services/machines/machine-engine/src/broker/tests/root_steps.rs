//! Root steps through the broker (C6): it carries a request to the root helper named in its
//! broker.json and brings the answer back, and says plainly when there is no helper. The helper
//! here is a stand-in on a real socket, served by this test's own account; the real helper's
//! checks are `services/machines/root-helper`'s tests.

use super::*;
use devagotchi_ipc::{bind_helper, current_uid, read_helper_request, write_helper_response};

fn broker_with_helper(directory: &tempfile::TempDir, socket: Option<&Path>) -> Arc<Broker> {
    let mut config = limited_config(directory, &[], 8);
    config.root_helper = socket.map(|socket| RootHelperSettings {
        socket: socket.display().to_string(),
        owner_uid: current_uid(),
    });
    Broker::open(
        config,
        &devagotchi_ipc::private_test_state(directory.path()),
    )
    .unwrap()
}

fn remote(remote: RemoteRequest) -> RemoteWireRequest {
    RemoteWireRequest {
        api_version: API_VERSION,
        remote,
    }
}

fn facts() -> RootHelperFacts {
    RootHelperFacts {
        hub: "0".repeat(64),
        machine: "web-1".into(),
        key_sha256: "1".repeat(64),
    }
}

#[tokio::test]
async fn the_broker_carries_a_step_to_its_helper_and_back() {
    use std::os::unix::fs::MetadataExt;
    let directory = tempfile::tempdir().unwrap();
    let helper = tempfile::tempdir().unwrap();
    let socket = helper.path().join("run").join("helper.sock");
    let gid = std::fs::metadata(helper.path()).unwrap().gid();
    let listener = bind_helper(&socket, current_uid(), gid).await.unwrap();
    let served = tokio::spawn(async move {
        let mut seen = Vec::new();
        for _ in 0..2 {
            let mut stream = listener.accept().await.unwrap();
            let request = read_helper_request(&mut stream).await.unwrap();
            let answer = match &request {
                RootHelperRequest::Facts {} => RootHelperResponse::Facts(facts()),
                RootHelperRequest::Run { step, wait_ms } => {
                    assert_eq!(*wait_ms, MAX_ROOT_STEP_WAIT_MS, "the wait is bounded");
                    RootHelperResponse::Step(RootStepState {
                        id: step.statement.clone(),
                        state: OperationState::Succeeded,
                        exit_code: Some(0),
                        output: "done\n".into(),
                        truncated: false,
                        ms: 5,
                    })
                }
            };
            write_helper_response(&mut stream, &answer).await.unwrap();
            seen.push(request);
        }
        seen
    });
    let broker = broker_with_helper(&directory, Some(&socket));
    let reply = broker
        .handle_remote(remote(RemoteRequest::RootHelper {}))
        .await
        .unwrap();
    assert!(matches!(reply, RemoteReply::RootHelper(f) if f == facts()));
    let reply = broker
        .handle_remote(remote(RemoteRequest::RootStep {
            step: SignedRootStep {
                statement: "the statement".into(),
                signature: "the signature".into(),
            },
            wait_ms: u64::MAX,
        }))
        .await
        .unwrap();
    let RemoteReply::RootStep(state) = reply else {
        panic!("{reply:?}");
    };
    // Carried as it came: the broker neither reads nor changes the statement.
    assert_eq!(state.id, "the statement");
    assert_eq!(state.output, "done\n");
    let seen = served.await.unwrap();
    assert!(
        matches!(&seen[1], RootHelperRequest::Run { step, .. } if step.signature == "the signature")
    );
    broker.shutdown().await;
}

#[tokio::test]
async fn no_helper_is_said_with_how_to_install_one() {
    let directory = tempfile::tempdir().unwrap();
    let broker = broker_with_helper(&directory, None);
    let refused = broker
        .handle_remote(remote(RemoteRequest::RootHelper {}))
        .await
        .unwrap_err();
    assert_eq!(refused.code, "root_helper_missing");
    assert!(
        refused.message.contains("--root-helper"),
        "{}",
        refused.message
    );
    // A broker.json naming a helper that is not running is the same refusal.
    let helper = tempfile::tempdir().unwrap();
    let broker_two = {
        let directory = tempfile::tempdir().unwrap();
        let broker = broker_with_helper(&directory, Some(&helper.path().join("helper.sock")));
        (directory, broker)
    };
    let refused = broker_two
        .1
        .handle_remote(remote(RemoteRequest::RootHelper {}))
        .await
        .unwrap_err();
    assert_eq!(refused.code, "root_helper_missing");
    broker.shutdown().await;
    broker_two.1.shutdown().await;
}
