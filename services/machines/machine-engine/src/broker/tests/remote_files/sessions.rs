//! Search sessions through an account's grant (remote file access 2, the parity plan's P13):
//! each step is admitted on its own with the session's root named to the grant, the session
//! is its account's, and a grant interrupted after the search started refuses the next read.
use super::*;

fn origin() -> GrantOrigin {
    GrantOrigin {
        hub: "b".repeat(64),
        machine: "files".into(),
        generation: "one".into(),
    }
}
fn as_account(account: &str) -> GrantActor {
    GrantActor {
        account: account.into(),
        principal: format!("@agent:{account}:builder"),
        client: "conversation".into(),
    }
}
/// The authority a hub would give for exactly the call the broker prepared, or the
/// broker's refusal to prepare it.
async fn admitted(
    broker: &Broker,
    actor: &GrantActor,
    input: &FileInvocation,
) -> BridgeResult<(GrantAuthority, GrantCall)> {
    let RemoteReply::Prepared {
        operation_key,
        input_sha256,
        call,
        ..
    } = wire(
        broker,
        RemoteRequest::PrepareFiles {
            origin: origin(),
            actor: actor.clone(),
            level: GrantLevel::Unsandboxed,
            invocation: input.clone(),
        },
    )
    .await?
    else {
        panic!("expected prepared files")
    };
    let now = now_ms() as i64;
    let authority = GrantAuthority {
        binding: GrantBinding {
            origin: origin(),
            account: actor.account.clone(),
            principal: actor.principal.clone(),
            admission_id: format!("file-{operation_key}"),
            grant_id: "session-grant".into(),
            grant_version: 1,
            operation_key,
            input_sha256,
            lease_sha256: None,
            effective: GrantItem {
                capability: call.capability,
                sandbox_level: call.level,
                selector: GrantSelector {
                    paths: Some(call.paths.clone()),
                    ..Default::default()
                },
            },
        },
        issued_at: now,
        expires_at: now + 30_000,
    };
    Ok((authority, call))
}
async fn step(
    broker: &Broker,
    actor: &GrantActor,
    authority: &GrantAuthority,
    input: &FileInvocation,
) -> BridgeResult<ResponseBody> {
    let RemoteReply::FileExecuted { outcome, .. } = wire(
        broker,
        RemoteRequest::ExecuteFiles {
            authority: authority.clone(),
            client: actor.client.clone(),
            invocation: input.clone(),
            step: FileStep::Operation {},
        },
    )
    .await?
    else {
        panic!("expected executed files")
    };
    outcome.into_result()
}
fn tree() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    for n in 0..6 {
        std::fs::write(
            directory.path().join(format!("f{n}.txt")),
            format!("before\nneedle {n}\nafter\n"),
        )
        .unwrap();
    }
    directory
}
fn start(directory: &tempfile::TempDir) -> FileOperation {
    FileOperation::SearchStart(
        serde_json::from_value(serde_json::json!({
            "path": directory.path().display().to_string(),
            "pattern": "needle",
            "target": "contents",
        }))
        .unwrap(),
    )
}
fn read_session(id: &str) -> FileOperation {
    FileOperation::SearchRead(SearchReadInput {
        search_id: id.into(),
        offset: 0,
        page_size: DEFAULT_SEARCH_PAGE,
        caller: None,
        detail: Default::default(),
    })
}

#[tokio::test]
async fn a_session_is_admitted_step_by_step_and_is_its_accounts_alone() {
    let directory = tree();
    let broker = open_broker(&directory, &[]);
    let owner = as_account("owner");
    let other = as_account("other");
    let root = dunce::canonicalize(directory.path())
        .unwrap()
        .display()
        .to_string();

    // Nobody holds a search yet: a list names no root, and says so.
    let list = invocation("list-none", FileOperation::SearchList(Default::default()));
    assert_eq!(
        admitted(&broker, &owner, &list).await.unwrap_err().code,
        REFUSAL_NO_SEARCHES_HELD
    );

    let started = invocation("start", start(&directory));
    let (authority, call) = admitted(&broker, &owner, &started).await.unwrap();
    assert!(call.paths.contains(&root), "{:?}", call.paths);
    let ResponseBody::SearchResults(first) =
        step(&broker, &owner, &authority, &started).await.unwrap()
    else {
        panic!("search_start answers its first page")
    };
    let id = first.search_id.clone();

    // A read names nothing but the ID; the broker names the root it searches to the grant.
    let read = invocation("read", read_session(&id));
    let (authority, call) = admitted(&broker, &owner, &read).await.unwrap();
    assert!(call.paths.contains(&root), "{:?}", call.paths);
    assert_eq!(call.capability, GrantCapability::FileRead);
    let ResponseBody::SearchResults(page) = step(&broker, &owner, &authority, &read).await.unwrap()
    else {
        panic!("search_read answers a page")
    };
    assert_eq!(page.search_id, id);

    // Another account neither reads, stops nor lists it: the ID names nothing for it.
    for (key, operation) in [
        ("other-read", read_session(&id)),
        (
            "other-stop",
            FileOperation::SearchStop(SearchStopInput {
                search_id: id.clone(),
                caller: None,
            }),
        ),
    ] {
        let input = invocation(key, operation);
        assert_eq!(
            admitted(&broker, &other, &input).await.unwrap_err().code,
            "search_not_found"
        );
    }
    let theirs = invocation("other-list", FileOperation::SearchList(Default::default()));
    assert_eq!(
        admitted(&broker, &other, &theirs).await.unwrap_err().code,
        REFUSAL_NO_SEARCHES_HELD
    );

    // The owner's list names the session's root and shows it.
    let list = invocation("list", FileOperation::SearchList(Default::default()));
    let (authority, call) = admitted(&broker, &owner, &list).await.unwrap();
    assert!(call.paths.contains(&root), "{:?}", call.paths);
    let ResponseBody::Searches(listed) = step(&broker, &owner, &authority, &list).await.unwrap()
    else {
        panic!("search_list answers the searches")
    };
    assert_eq!(listed.searches.len(), 1);
    assert_eq!(listed.searches[0].search_id, id);

    let stop = invocation(
        "stop",
        FileOperation::SearchStop(SearchStopInput {
            search_id: id.clone(),
            caller: None,
        }),
    );
    let (authority, _) = admitted(&broker, &owner, &stop).await.unwrap();
    let ResponseBody::SearchResults(stopped) =
        step(&broker, &owner, &authority, &stop).await.unwrap()
    else {
        panic!("search_stop answers where it stopped")
    };
    assert!(!stopped.running);
    broker.shutdown().await;
}

#[tokio::test]
async fn a_grant_ended_after_the_search_started_refuses_the_next_read() {
    let directory = tree();
    let broker = open_broker(&directory, &[]);
    let owner = as_account("owner");
    let started = invocation("start", start(&directory));
    let (authority, _) = admitted(&broker, &owner, &started).await.unwrap();
    let ResponseBody::SearchResults(first) =
        step(&broker, &owner, &authority, &started).await.unwrap()
    else {
        panic!("search_start answers its first page")
    };

    // A grant that no longer covers the root: the read is refused at admission.
    let read = invocation("narrowed", read_session(&first.search_id));
    let (mut narrowed, _) = admitted(&broker, &owner, &read).await.unwrap();
    narrowed.binding.effective.selector.paths = Some(vec![
        std::env::temp_dir().join("elsewhere").display().to_string(),
    ]);
    assert_eq!(
        step(&broker, &owner, &narrowed, &read)
            .await
            .unwrap_err()
            .code,
        "outside_grant"
    );

    // The hub interrupts the grant (revoked): the next read is refused, though the search
    // goes on being held.
    let RemoteReply::Interrupted { .. } = wire(
        &broker,
        RemoteRequest::Interrupt {
            notice: GrantInterruption {
                origin: origin(),
                grant_id: "session-grant".into(),
                minimum_version: 2,
            },
        },
    )
    .await
    .unwrap() else {
        panic!("interrupted")
    };
    let read = invocation("revoked", read_session(&first.search_id));
    let (authority, _) = admitted(&broker, &owner, &read).await.unwrap();
    assert_eq!(
        step(&broker, &owner, &authority, &read)
            .await
            .unwrap_err()
            .code,
        "authority_revoked"
    );
    broker.shutdown().await;
}
