use super::*;
use std::process::Stdio;
use tokio::process::Command;
use tokio::time::Instant;

fn spawn(script: &str) -> Child {
    let mut command = Command::new("/bin/sh");
    command
        .args(["-c", script])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    configure(&mut command);
    command.spawn().unwrap()
}

async fn owned(child: &mut Child) -> OwnedTree {
    let tree = OwnedTree::adopt(child, Scope::Group).await.ok().unwrap();
    assert!(
        tree.root.is_some(),
        "this kernel should offer pidfd_open (Linux 5.3+)"
    );
    tree
}

#[tokio::test]
async fn a_pidfd_is_readable_when_the_root_exits_and_not_before() {
    let mut child = spawn("sleep 0.5");
    let tree = owned(&mut child).await;
    let root = tree.root.as_ref().unwrap();
    assert!(
        timeout(Duration::from_millis(100), root.readable())
            .await
            .is_err(),
        "readable while the root still runs"
    );
    let began = Instant::now();
    tree.root_exit(&mut child).await.unwrap();
    assert!(began.elapsed() < Duration::from_secs(10));
    // Observed without reaping: the status is still there to collect.
    assert!(root_exited_without_reaping(tree.pid).unwrap());
    assert!(child.wait().await.unwrap().success());
}

#[tokio::test]
async fn members_that_outlive_the_root_are_waited_for_by_their_exits() {
    // More members than are watched at once: they are watched in turns.
    let mut child = spawn("i=0; while [ $i -lt 100 ]; do sleep 0.4 & i=$((i+1)); done; exit 0");
    let tree = owned(&mut child).await;
    tree.root_exit(&mut child).await.unwrap();
    assert!(
        !group_members(tree.pid).unwrap().is_empty(),
        "members outlive the root"
    );
    let began = Instant::now();
    timeout(Duration::from_secs(20), tree.members_settled())
        .await
        .expect("settled")
        .unwrap();
    assert!(group_members(tree.pid).unwrap().is_empty());
    assert!(began.elapsed() < Duration::from_secs(20));
    child.wait().await.unwrap();
}

#[tokio::test]
async fn termination_ends_root_and_members_and_verifies_it() {
    let mut child = spawn("sleep 30 & sleep 30");
    let tree = owned(&mut child).await;
    while group_members(tree.pid).unwrap().len() < 2 {
        sleep(Duration::from_millis(10)).await;
    }
    tree.terminate().await.unwrap();
    assert!(group_members(tree.pid).unwrap().is_empty());
    assert!(!child.wait().await.unwrap().success());
}

#[tokio::test]
async fn a_member_that_ignores_sigterm_is_killed_after_the_grace() {
    let mut child = spawn("trap '' TERM; sleep 30 & wait");
    let tree = owned(&mut child).await;
    while group_members(tree.pid).unwrap().len() < 2 {
        sleep(Duration::from_millis(10)).await;
    }
    let began = Instant::now();
    tree.terminate().await.unwrap();
    // The root ignored SIGTERM, so the grace ran out before SIGKILL ended it.
    assert!(began.elapsed() >= TERM_GRACE, "{:?}", began.elapsed());
    assert!(group_members(tree.pid).unwrap().is_empty());
    child.wait().await.unwrap();
}

#[tokio::test]
async fn a_descendant_that_leaves_the_group_does_not_hold_settlement() {
    // setsid starts a new session: outside the owned group, as SCOPE says.
    let mut child = spawn("setsid sleep 3 & sleep 0.2; exit 0");
    let tree = owned(&mut child).await;
    tree.root_exit(&mut child).await.unwrap();
    let began = Instant::now();
    tree.members_settled().await.unwrap();
    assert!(
        began.elapsed() < Duration::from_secs(2),
        "{:?}",
        began.elapsed()
    );
    child.wait().await.unwrap();
}

#[tokio::test]
async fn a_member_that_leaves_after_it_is_watched_does_not_hold_settlement() {
    // In the group when settlement starts watching it, then out of it by setsid without
    // exiting: settlement ends when it leaves, not when it exits three seconds later.
    let mut child = spawn("(sleep 0.3; exec setsid sleep 3) & exit 0");
    let tree = owned(&mut child).await;
    tree.root_exit(&mut child).await.unwrap();
    assert!(
        !group_members(tree.pid).unwrap().is_empty(),
        "still a member"
    );
    let began = Instant::now();
    tree.members_settled().await.unwrap();
    assert!(
        began.elapsed() < Duration::from_secs(2),
        "{:?}",
        began.elapsed()
    );
    child.wait().await.unwrap();
}
