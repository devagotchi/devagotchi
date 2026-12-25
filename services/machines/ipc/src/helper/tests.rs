//! The helper's socket on the real OS, as the account running the tests: it stands in for both
//! root (the owner) and the broker's account (the peer), except where a test makes them differ.

use std::os::unix::fs::{MetadataExt, PermissionsExt};

use super::*;

fn group(dir: &Path) -> u32 {
    std::fs::metadata(dir).unwrap().gid()
}

fn facts() -> RootHelperFacts {
    RootHelperFacts {
        hub: "0".repeat(64),
        machine: "web-1".into(),
        key_sha256: "1".repeat(64),
    }
}

/// Answer one connection's request with the helper's facts.
async fn serve_once(listener: HelperListener) -> BridgeResult<()> {
    let mut stream = listener.accept().await?;
    let request = read_helper_request(&mut stream).await?;
    assert!(matches!(request, RootHelperRequest::Facts {}));
    write_helper_response(&mut stream, &RootHelperResponse::Facts(facts())).await
}

#[tokio::test]
async fn the_peer_asks_and_the_owner_answers() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("helper").join("helper.sock");
    let listener = bind_helper(&socket, current_uid(), group(dir.path()))
        .await
        .unwrap();
    let directory = std::fs::metadata(socket.parent().unwrap()).unwrap();
    assert_eq!(directory.mode() & 0o777, 0o750);
    assert_eq!(std::fs::metadata(&socket).unwrap().mode() & 0o777, 0o660);
    let served = tokio::spawn(serve_once(listener));
    let answer = helper_request(&socket, current_uid(), &RootHelperRequest::Facts {})
        .await
        .unwrap();
    assert!(matches!(answer, RootHelperResponse::Facts(f) if f == facts()));
    served.await.unwrap().unwrap();
    // The socket goes with the listener.
    assert!(!socket.exists());
}

#[tokio::test]
async fn another_account_is_refused_by_the_helper() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("helper").join("helper.sock");
    let listener = bind_helper(&socket, current_uid() + 1, group(dir.path()))
        .await
        .unwrap();
    let served = tokio::spawn(async move { listener.accept().await.map(|_| ()) });
    let asked = helper_request(&socket, current_uid(), &RootHelperRequest::Facts {}).await;
    assert_eq!(served.await.unwrap().unwrap_err().code, "peer_identity");
    assert!(asked.is_err());
}

#[tokio::test]
async fn the_broker_refuses_a_helper_that_is_not_the_owner() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("helper").join("helper.sock");
    let _listener = bind_helper(&socket, current_uid(), group(dir.path()))
        .await
        .unwrap();
    // Root is the owner in production: a socket this account owns is not root's.
    let refused = helper_request(&socket, current_uid() + 1, &RootHelperRequest::Facts {})
        .await
        .unwrap_err();
    assert_eq!(refused.code, "root_helper_missing");
    // A directory others may write in could hold anyone's socket.
    std::fs::set_permissions(
        socket.parent().unwrap(),
        std::fs::Permissions::from_mode(0o770),
    )
    .unwrap();
    let refused = helper_request(&socket, current_uid(), &RootHelperRequest::Facts {})
        .await
        .unwrap_err();
    assert_eq!(refused.code, "root_helper_missing");
}

#[tokio::test]
async fn no_helper_is_said_plainly() {
    let dir = tempfile::tempdir().unwrap();
    let refused = helper_request(
        &dir.path().join("helper.sock"),
        current_uid(),
        &RootHelperRequest::Facts {},
    )
    .await
    .unwrap_err();
    assert_eq!(refused.code, "root_helper_missing");
}

#[tokio::test]
async fn a_left_socket_is_replaced_and_a_live_one_is_not() {
    let dir = tempfile::tempdir().unwrap();
    let socket = dir.path().join("helper").join("helper.sock");
    // A crash leaves the file behind with nothing listening on it.
    std::fs::create_dir(socket.parent().unwrap()).unwrap();
    drop(std::os::unix::net::UnixListener::bind(&socket).unwrap());
    assert!(socket.exists());
    let live = bind_helper(&socket, current_uid(), group(dir.path()))
        .await
        .unwrap();
    assert_eq!(
        bind_helper(&socket, current_uid(), group(dir.path()))
            .await
            .err()
            .unwrap()
            .code,
        "socket_in_use"
    );
    drop(live);
}
