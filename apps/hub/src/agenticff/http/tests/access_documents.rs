//! The PDF tools and search sessions through a hub with its own accounts (the documents plan's
//! DOC6, the parity plan's P13): each call is admitted as `read_file` and `write_file` are,
//! every path it names declared and checked against the caller's grant. A path outside the
//! grant, a write without its guard, a revoked grant (the next call and the next
//! `search_read`) and a machine too old for remote file access 2 are each refused with their
//! code, and none of them sends the machine a job. The machine's broker is played here; the
//! broker's own half runs for real in `apps/devagotchi/tests/documents_account/main.rs` and
//! `services/machines/machine-engine/src/broker/tests/remote_files/sessions.rs`.
use super::{
    access_execution::person,
    access_reads::{requested_item, token},
    access_requests::connect,
    access_run::{answer, next},
    principals::Admin,
    *,
};
use crate::{
    identity::accounts::api_keys::Scope,
    machines::access::{Access, REFUSAL_MACHINE_UPDATE_REQUIRED},
};
use devagotchi_contracts::*;
use tokio::sync::mpsc;

pub(super) type Calls = mpsc::Receiver<(u64, RemoteWireRequest)>;

/// A grant to write under /work, approved for an hour, and a key bound to its agent.
pub(super) async fn granted(admin: &Admin) -> (String, String) {
    let pending = requested_item(
        admin,
        json!({"capability":"fs.write","sandbox_level":"workspace-write",
            "selector":{"paths":["/work"]}}),
    )
    .await;
    let (status, value, _) = response(
        admin
            .request(
                Method::POST,
                &format!("/api/v1/access-requests/{}/approve", pending.request_ids[0]),
            )
            .header("idempotency-key", "documents-approve")
            .json(&json!({"version":1,"duration":"1h"})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{value}");
    let grant = value["result"]["grant_id"].as_str().unwrap().to_owned();
    let (_, bearer) = token(
        admin,
        vec![Scope::FilesRead, Scope::FilesWrite],
        None,
        None,
        true,
    )
    .await;
    (grant, bearer)
}

/// The machine's broker for one admitted call: it speaks remote file access `version`,
/// prepares the paths the invocation names and those `named` in turn (a markdown's images, a
/// session's root), answers `outcome`, and a read is finished. With an older `version` the
/// hub refuses before it prepares anything: `None`.
pub(super) async fn broker(
    admin: &Admin,
    calls: &mut Calls,
    version: u32,
    named: &[&str],
    outcome: FileOutcome,
) -> Option<FileInvocation> {
    let (id, request) = next(calls).await;
    assert!(
        matches!(request, RemoteRequest::FileCapabilities {}),
        "{request:?}"
    );
    answer(
        admin,
        id,
        RemoteReply::FileCapabilities {
            version,
            sandbox_levels: vec![GrantLevel::WorkspaceWrite],
        },
    );
    if version < REMOTE_FILE_ACCESS_JOBS {
        return None;
    }
    let (id, request) = next(calls).await;
    let RemoteRequest::PrepareFiles { invocation, .. } = request else {
        panic!("file prepare: {request:?}")
    };
    let mut call = GrantCall::new(invocation.action().capability(), GrantLevel::WorkspaceWrite);
    call.paths = invocation
        .paths()
        .into_iter()
        .chain(named.iter().copied())
        .map(str::to_owned)
        .collect();
    let outside = call.paths.iter().any(|path| !path.starts_with("/work"));
    answer(
        admin,
        id,
        RemoteReply::Prepared {
            action: invocation.action(),
            operation_key: invocation.key.clone(),
            input_sha256: "a".repeat(64),
            call,
        },
    );
    // A path outside the grant is never admitted, so nothing more reaches the machine.
    if outside {
        return Some(invocation);
    }
    let (id, request) = next(calls).await;
    let RemoteRequest::ExecuteFiles {
        invocation: executed,
        step: FileStep::Operation {},
        ..
    } = request
    else {
        panic!("file execution: {request:?}")
    };
    assert_eq!(executed.key, invocation.key);
    let operation_id = format!("file-{}", invocation.key);
    answer(
        admin,
        id,
        RemoteReply::FileExecuted {
            operation_id: operation_id.clone(),
            outcome,
            replayed: false,
        },
    );
    if invocation.action() == GrantAction::FileRead {
        let (id, request) = next(calls).await;
        assert!(
            matches!(request, RemoteRequest::FinishFiles { .. }),
            "{request:?}"
        );
        answer(
            admin,
            id,
            RemoteReply::FileFinished {
                operation_id,
                error_code: None,
            },
        );
    }
    Some(invocation)
}

fn written(path: &str) -> FileOutcome {
    FileOutcome::Ok(ResponseBody::DocumentWritten(DocumentWritten {
        path: path.into(),
        size: 900,
        sha256: "b".repeat(64),
        created: true,
        pages: Some(1),
        sheets: None,
        cells: None,
        part: None,
        replacements: None,
    }))
}
fn pages() -> FileOutcome {
    FileOutcome::Ok(ResponseBody::Pdf(
        serde_json::from_value(
            json!({"path":"/work/out.pdf","total_pages":1,"from":0,"to":1,
            "pages":[{"page":1,"text":"Out"}],"encrypted":false,"sha256":"b".repeat(64)}),
        )
        .unwrap(),
    ))
}
fn results(id: &str, running: bool) -> FileOutcome {
    FileOutcome::Ok(ResponseBody::SearchResults(SearchResults {
        search_id: id.into(),
        path: "/work".into(),
        matches: Vec::new(),
        offset: 0,
        next_offset: 0,
        found: 0,
        files_searched: 3,
        files_skipped: 0,
        running,
        complete: !running,
        stopped_by: None,
        error: None,
        next: None,
    }))
}
pub(super) fn operation(invocation: &FileInvocation) -> &FileOperation {
    let FileIntent::Operation { operation } = &invocation.intent else {
        panic!("one operation: {invocation:?}")
    };
    operation
}
pub(super) fn ok(result: &Value) -> Value {
    assert_ne!(result["isError"], true, "{result}");
    devagotchi_mcp::outputs::payload_of(result)
}
pub(super) fn refused_with(result: &Value, code: &str) -> Value {
    assert_eq!(result["isError"], true, "{result}");
    let refusal = devagotchi_mcp::outputs::payload_of(result);
    assert_eq!(refusal["code"], code, "{result}");
    refusal
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_pdf_tools_and_search_sessions_work_through_an_account_hub() {
    let admin = or_skip!(Admin::new());
    let (_, bearer) = granted(&admin).await;
    let mut agent = person(bearer);
    let mut calls = connect(&admin).await;
    let hub = &admin.hub;

    // Before any search the broker names no root to admit: the hub answers the empty list.
    let nothing_held = async {
        let (id, request) = next(&mut calls).await;
        assert!(
            matches!(request, RemoteRequest::FileCapabilities {}),
            "{request:?}"
        );
        answer(
            &admin,
            id,
            RemoteReply::FileCapabilities {
                version: REMOTE_FILE_ACCESS_VERSION,
                sandbox_levels: vec![GrantLevel::WorkspaceWrite],
            },
        );
        let (id, request) = next(&mut calls).await;
        assert!(
            matches!(request, RemoteRequest::PrepareFiles { .. }),
            "{request:?}"
        );
        admin.hub.hub.links.answer_remote_for_test(
            "lab",
            id,
            RemoteWireResponse::Error(BridgeError::new(REFUSAL_NO_SEARCHES_HELD, "none held")),
        );
    };
    let (result, ()) = tokio::join!(
        hub.call(&mut agent, "search_list", json!({"machine":"lab"})),
        nothing_held
    );
    assert_eq!(ok(&result)["searches"], json!([]));

    // write_pdf: the markdown's image is named to the grant with the PDF it makes.
    let (result, invocation) = tokio::join!(
        hub.call(
            &mut agent,
            "write_pdf",
            json!({"machine":"lab","path":"/work/out.pdf","idempotency_key":"write-out",
                "markdown":"# Out\n\n![dot](/work/dot.png)"})
        ),
        broker(
            &admin,
            &mut calls,
            REMOTE_FILE_ACCESS_VERSION,
            &["/work/dot.png"],
            written("/work/out.pdf")
        )
    );
    assert_eq!(ok(&result)["pages"], 1);
    let invocation = invocation.unwrap();
    assert_eq!(invocation.key, "write-out");
    assert!(matches!(operation(&invocation), FileOperation::PdfWrite(_)));

    // read_pdf: a read, finished after its one page of answer.
    let (result, invocation) = tokio::join!(
        hub.call(
            &mut agent,
            "read_pdf",
            json!({"machine":"lab","path":"/work/out.pdf"})
        ),
        broker(&admin, &mut calls, REMOTE_FILE_ACCESS_VERSION, &[], pages())
    );
    assert_eq!(ok(&result)["pages"][0]["text"], "Out");
    assert_eq!(invocation.unwrap().action(), GrantAction::FileRead);

    // edit_pdf: in place with its guard; the PDF it merges is named too.
    let (result, invocation) = tokio::join!(
        hub.call(
            &mut agent,
            "edit_pdf",
            json!({"machine":"lab","path":"/work/out.pdf","idempotency_key":"edit-out",
                "expected_sha256":"b".repeat(64),
                "operations":[{"op":"merge","source_path":"/work/more.pdf"}]})
        ),
        broker(
            &admin,
            &mut calls,
            REMOTE_FILE_ACCESS_VERSION,
            &[],
            written("/work/out.pdf")
        )
    );
    ok(&result);
    assert_eq!(
        invocation.unwrap().paths(),
        ["/work/out.pdf", "/work/more.pdf"]
    );

    // A search session, step by step; after the start, the broker names the root.
    let (result, invocation) = tokio::join!(
        hub.call(
            &mut agent,
            "search_start",
            json!({"machine":"lab","path":"/work","pattern":"TODO"})
        ),
        broker(
            &admin,
            &mut calls,
            REMOTE_FILE_ACCESS_VERSION,
            &[],
            results("s1", true)
        )
    );
    assert_eq!(ok(&result)["search_id"], "s1");
    assert_eq!(invocation.unwrap().paths(), ["/work"]);
    for (tool, arguments, outcome) in [
        (
            "search_read",
            json!({"machine":"lab","search_id":"s1"}),
            results("s1", true),
        ),
        (
            "search_stop",
            json!({"machine":"lab","search_id":"s1"}),
            results("s1", false),
        ),
        (
            "search_list",
            json!({"machine":"lab"}),
            FileOutcome::Ok(ResponseBody::Searches(SearchList {
                searches: Vec::new(),
            })),
        ),
    ] {
        let (result, invocation) = tokio::join!(
            hub.call(&mut agent, tool, arguments),
            broker(
                &admin,
                &mut calls,
                REMOTE_FILE_ACCESS_VERSION,
                &["/work"],
                outcome
            )
        );
        ok(&result);
        let invocation = invocation.unwrap();
        assert!(invocation.paths().is_empty(), "{tool}: {invocation:?}");
        assert_eq!(invocation.action(), GrantAction::FileRead, "{tool}");
    }
    assert!(calls.try_recv().is_err(), "no call beyond the tools'");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn outside_the_grant_unguarded_revoked_and_an_older_machine_are_refused() {
    let admin = or_skip!(Admin::new());
    let (grant, bearer) = granted(&admin).await;
    let mut agent = person(bearer);
    let mut calls = connect(&admin).await;
    let hub = &admin.hub;

    // A machine whose broker speaks remote file access 1 is never sent the job.
    let (result, prepared) = tokio::join!(
        hub.call(
            &mut agent,
            "write_pdf",
            json!({"machine":"lab","path":"/work/new.pdf","markdown":"# New",
                "idempotency_key":"old-broker"})
        ),
        broker(
            &admin,
            &mut calls,
            REMOTE_FILE_ACCESS_FIRST,
            &[],
            written("/work/new.pdf")
        )
    );
    assert!(prepared.is_none());
    let refusal = refused_with(&result, REFUSAL_MACHINE_UPDATE_REQUIRED);
    assert!(
        refusal["message"]
            .as_str()
            .unwrap()
            .contains("machine_update"),
        "{refusal}"
    );
    assert!(calls.try_recv().is_err(), "an older broker got a job");

    // A path outside the grant: no grant covers the call.
    let (result, _) = tokio::join!(
        hub.call(
            &mut agent,
            "read_pdf",
            json!({"machine":"lab","path":"/elsewhere/a.pdf"})
        ),
        broker(&admin, &mut calls, REMOTE_FILE_ACCESS_VERSION, &[], pages())
    );
    refused_with(&result, "grant_required");
    // So is an image a markdown names outside it, though the PDF is inside.
    let (result, _) = tokio::join!(
        hub.call(
            &mut agent,
            "write_pdf",
            json!({"machine":"lab","path":"/work/leak.pdf","idempotency_key":"leak",
                "markdown":"![secret](/elsewhere/secret.png)"})
        ),
        broker(
            &admin,
            &mut calls,
            REMOTE_FILE_ACCESS_VERSION,
            &["/elsewhere/secret.png"],
            written("/work/leak.pdf")
        )
    );
    refused_with(&result, "grant_required");
    assert!(
        calls.try_recv().is_err(),
        "a refused call reached the machine"
    );

    // Writes without their guard are refused before the machine hears of them.
    for (tool, arguments) in [
        (
            "write_pdf",
            json!({"machine":"lab","path":"/work/out.pdf","markdown":"x","overwrite":true,
                "idempotency_key":"no-guard"}),
        ),
        (
            "edit_pdf",
            json!({"machine":"lab","path":"/work/out.pdf","idempotency_key":"no-guard-edit",
                "operations":[{"op":"rotate","pages":[1],"degrees":90}]}),
        ),
    ] {
        let result = hub.call(&mut agent, tool, arguments).await;
        refused_with(&result, "file_guard_required");
    }
    let result = hub
        .call(
            &mut agent,
            "write_pdf",
            json!({"machine":"lab","path":"/work/new.pdf","markdown":"x"}),
        )
        .await;
    refused_with(&result, "retry_key_required");
    assert!(
        calls.try_recv().is_err(),
        "an unguarded write reached the machine"
    );

    // A session started under the grant; the grant revoked; the next read and the next
    // document call are refused, and the machine is asked nothing.
    let (result, _) = tokio::join!(
        hub.call(
            &mut agent,
            "search_start",
            json!({"machine":"lab","path":"/work","pattern":"TODO"})
        ),
        broker(
            &admin,
            &mut calls,
            REMOTE_FILE_ACCESS_VERSION,
            &[],
            results("s1", true)
        )
    );
    ok(&result);
    Access::new(admin.hub.accounts.clone())
        .revoke(&admin.owner, &grant, 1, "documents-revoked")
        .await
        .unwrap();
    let result = hub
        .call(
            &mut agent,
            "search_read",
            json!({"machine":"lab","search_id":"s1"}),
        )
        .await;
    refused_with(&result, "grant_required");
    let result = hub
        .call(
            &mut agent,
            "read_pdf",
            json!({"machine":"lab","path":"/work/out.pdf"}),
        )
        .await;
    refused_with(&result, "grant_required");
    assert!(
        calls.try_recv().is_err(),
        "a call after revocation reached the machine"
    );
}
