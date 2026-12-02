//! The Excel tools through a hub with its own accounts (the documents plan's DOC3, pattern
//! D10): admitted as the PDF tools are (`access_documents.rs`), every path a job names
//! declared and checked against the caller's grant, the CSV a write reads included. A path
//! outside the grant, a write without its guard and a machine too old for remote file access
//! 3 (one that speaks 2 included) are each refused with their code, and none of them sends
//! the machine a job. The
//! machine's broker is played here; the broker's own half runs for real in
//! `runtime/devagotchi/tests/documents_account/main.rs`.
use super::{
    access_documents::{Calls, broker, granted, ok, operation, refused_with},
    access_execution::person,
    access_requests::connect,
    access_run::{answer, next},
    principals::Admin,
    *,
};
use crate::machines::access::REFUSAL_MACHINE_UPDATE_REQUIRED;
use devagotchi_contracts::*;

fn written(path: &str) -> FileOutcome {
    FileOutcome::Ok(ResponseBody::DocumentWritten(DocumentWritten {
        path: path.into(),
        size: 5000,
        sha256: "c".repeat(64),
        created: true,
        pages: None,
        sheets: Some(1),
        cells: Some(4),
        part: None,
        replacements: None,
    }))
}

fn cells() -> FileOutcome {
    FileOutcome::Ok(ResponseBody::Xlsx(
        serde_json::from_value(json!({"path":"/work/book.xlsx","sheet":"S",
            "sheets":[{"name":"S","rows":2,"cols":2}],"range":"A1:B2","from_row":1,
            "rows":"item,total\na,2","sha256":"c".repeat(64)}))
        .unwrap(),
    ))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_excel_tools_work_through_an_account_hub_and_refuse_what_they_must() {
    let admin = or_skip!(Admin::new());
    let (_, bearer) = granted(&admin).await;
    let mut agent = person(bearer);
    let mut calls = connect(&admin).await;
    let hub = &admin.hub;

    // write_xlsx from a CSV: the CSV is declared to the grant with the workbook it makes.
    let (result, invocation) = tokio::join!(
        hub.call(
            &mut agent,
            "write_xlsx",
            json!({"machine":"lab","path":"/work/book.xlsx","idempotency_key":"write-book",
                "source_path":"/work/rows.csv"})
        ),
        broker(
            &admin,
            &mut calls,
            REMOTE_FILE_ACCESS_VERSION,
            &[],
            written("/work/book.xlsx")
        )
    );
    assert_eq!(ok(&result)["cells"], 4);
    let invocation = invocation.unwrap();
    assert!(matches!(
        operation(&invocation),
        FileOperation::XlsxWrite(_)
    ));
    assert_eq!(invocation.paths(), ["/work/book.xlsx", "/work/rows.csv"]);

    // read_xlsx: a read, finished after its answer.
    let (result, invocation) = tokio::join!(
        hub.call(
            &mut agent,
            "read_xlsx",
            json!({"machine":"lab","path":"/work/book.xlsx","range":"S!A1:B2"})
        ),
        broker(&admin, &mut calls, REMOTE_FILE_ACCESS_VERSION, &[], cells())
    );
    assert_eq!(ok(&result)["rows"], "item,total\na,2");
    assert_eq!(invocation.unwrap().action(), GrantAction::FileRead);

    // edit_xlsx into a new file: both paths named.
    let (result, invocation) = tokio::join!(
        hub.call(
            &mut agent,
            "edit_xlsx",
            json!({"machine":"lab","path":"/work/book.xlsx","idempotency_key":"edit-book",
                "range":"S!B2","rows":[[5]],"output_path":"/work/copy.xlsx"})
        ),
        broker(
            &admin,
            &mut calls,
            REMOTE_FILE_ACCESS_VERSION,
            &[],
            written("/work/copy.xlsx")
        )
    );
    ok(&result);
    assert_eq!(
        invocation.unwrap().paths(),
        ["/work/book.xlsx", "/work/copy.xlsx"]
    );

    // A CSV outside the grant: no grant covers the call.
    let (result, _) = tokio::join!(
        hub.call(
            &mut agent,
            "write_xlsx",
            json!({"machine":"lab","path":"/work/leak.xlsx","idempotency_key":"leak-book",
                "source_path":"/elsewhere/secret.csv"})
        ),
        broker(
            &admin,
            &mut calls,
            REMOTE_FILE_ACCESS_VERSION,
            &[],
            written("/work/leak.xlsx")
        )
    );
    refused_with(&result, "grant_required");

    // Writes without their guard are refused before the machine hears of them.
    for (tool, arguments) in [
        (
            "write_xlsx",
            json!({"machine":"lab","path":"/work/book.xlsx","overwrite":true,
                "sheets":[{"name":"S"}],"idempotency_key":"no-guard-book"}),
        ),
        (
            "edit_xlsx",
            json!({"machine":"lab","path":"/work/book.xlsx","range":"S!A1","rows":[[1]],
                "idempotency_key":"no-guard-edit-book"}),
        ),
    ] {
        let result = hub.call(&mut agent, tool, arguments).await;
        refused_with(&result, "file_guard_required");
    }
    assert!(
        calls.try_recv().is_err(),
        "a refused call reached the machine"
    );

    // A machine whose broker speaks remote file access 1 is never sent the job.
    let (result, prepared) = tokio::join!(
        hub.call(
            &mut agent,
            "read_xlsx",
            json!({"machine":"lab","path":"/work/book.xlsx"})
        ),
        broker(&admin, &mut calls, REMOTE_FILE_ACCESS_FIRST, &[], cells())
    );
    assert!(prepared.is_none());
    refused_with(&result, REFUSAL_MACHINE_UPDATE_REQUIRED);
    assert!(calls.try_recv().is_err(), "an older broker got a job");
}

/// A broker that speaks remote file access 2 (the PDF jobs, built before the Excel ones) is
/// asked only its capabilities: every Excel tool is refused `machine_update_required`, naming
/// `machine_update`, before anything it cannot parse is sent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_broker_that_speaks_version_2_is_never_sent_an_excel_job() {
    let admin = or_skip!(Admin::new());
    let (_, bearer) = granted(&admin).await;
    let mut agent = person(bearer);
    let mut calls = connect(&admin).await;
    let hub = &admin.hub;
    let capabilities_only = async |calls: &mut Calls| {
        let (id, request) = next(calls).await;
        assert!(
            matches!(request, RemoteRequest::FileCapabilities {}),
            "{request:?}"
        );
        answer(
            &admin,
            id,
            RemoteReply::FileCapabilities {
                version: REMOTE_FILE_ACCESS_JOBS,
                sandbox_levels: vec![GrantLevel::WorkspaceWrite],
            },
        );
    };
    for (tool, arguments) in [
        (
            "read_xlsx",
            json!({"machine":"lab","path":"/work/book.xlsx"}),
        ),
        (
            "write_xlsx",
            json!({"machine":"lab","path":"/work/new.xlsx","sheets":[{"name":"S"}],
                "idempotency_key":"v2-write"}),
        ),
        (
            "edit_xlsx",
            json!({"machine":"lab","path":"/work/book.xlsx","range":"S!A1","rows":[[1]],
                "expected_sha256":"c".repeat(64),"idempotency_key":"v2-edit"}),
        ),
    ] {
        let (result, ()) = tokio::join!(
            hub.call(&mut agent, tool, arguments),
            capabilities_only(&mut calls)
        );
        let refusal = refused_with(&result, REFUSAL_MACHINE_UPDATE_REQUIRED);
        assert!(
            refusal["message"]
                .as_str()
                .unwrap()
                .contains("machine_update lab"),
            "{tool}: {refusal}"
        );
        assert!(
            calls.try_recv().is_err(),
            "{tool} reached a version 2 broker"
        );
    }
}
