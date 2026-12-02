//! The Word tools through a hub with its own accounts (the documents plan's DOC4, pattern
//! D10): admitted as the PDF and Excel tools are (`access_documents.rs`,
//! `access_documents_xlsx.rs`), every path a job names declared and checked against the
//! caller's grant, the markdown a write reads included. A path outside the grant, a write
//! without its guard and a machine too old for remote file access 4 (one that speaks 3
//! included) are each refused with their code, and none of them sends the machine a job. The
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
        sheets: None,
        cells: None,
        part: None,
        replacements: None,
    }))
}

fn outline() -> FileOutcome {
    FileOutcome::Ok(ResponseBody::Docx(
        serde_json::from_value(json!({"path":"/work/report.docx","part":"document",
            "parts":["document","header1"],"mode":"outline","outline":[{"index":0,
            "kind":"heading","style":"Heading1","text":"Report"}],"from":0,"total":1,
            "sha256":"c".repeat(64)}))
        .unwrap(),
    ))
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_word_tools_work_through_an_account_hub_and_refuse_what_they_must() {
    let admin = or_skip!(Admin::new());
    let (_, bearer) = granted(&admin).await;
    let mut agent = person(bearer);
    let mut calls = connect(&admin).await;
    let hub = &admin.hub;

    // write_docx from a markdown file: the file is declared to the grant with the document
    // it makes.
    let (result, invocation) = tokio::join!(
        hub.call(
            &mut agent,
            "write_docx",
            json!({"machine":"lab","path":"/work/report.docx","idempotency_key":"write-report",
                "source_path":"/work/notes.md"})
        ),
        broker(
            &admin,
            &mut calls,
            REMOTE_FILE_ACCESS_VERSION,
            &[],
            written("/work/report.docx")
        )
    );
    assert_eq!(ok(&result)["path"], "/work/report.docx");
    let invocation = invocation.unwrap();
    assert!(matches!(
        operation(&invocation),
        FileOperation::DocxWrite(_)
    ));
    assert_eq!(invocation.paths(), ["/work/report.docx", "/work/notes.md"]);

    // read_docx: a read, finished after its answer.
    let (result, invocation) = tokio::join!(
        hub.call(
            &mut agent,
            "read_docx",
            json!({"machine":"lab","path":"/work/report.docx","mode":"outline"})
        ),
        broker(
            &admin,
            &mut calls,
            REMOTE_FILE_ACCESS_VERSION,
            &[],
            outline()
        )
    );
    assert_eq!(ok(&result)["outline"][0]["text"], "Report");
    assert_eq!(invocation.unwrap().action(), GrantAction::FileRead);

    // edit_docx into a new file: both paths named.
    let (result, invocation) = tokio::join!(
        hub.call(
            &mut agent,
            "edit_docx",
            json!({"machine":"lab","path":"/work/report.docx","idempotency_key":"edit-report",
                "old_xml":"<w:t>Report</w:t>","new_xml":"<w:t>Summary</w:t>",
                "output_path":"/work/copy.docx"})
        ),
        broker(
            &admin,
            &mut calls,
            REMOTE_FILE_ACCESS_VERSION,
            &[],
            written("/work/copy.docx")
        )
    );
    ok(&result);
    assert_eq!(
        invocation.unwrap().paths(),
        ["/work/report.docx", "/work/copy.docx"]
    );

    // A markdown file outside the grant: no grant covers the call.
    let (result, _) = tokio::join!(
        hub.call(
            &mut agent,
            "write_docx",
            json!({"machine":"lab","path":"/work/leak.docx","idempotency_key":"leak-report",
                "source_path":"/elsewhere/secret.md"})
        ),
        broker(
            &admin,
            &mut calls,
            REMOTE_FILE_ACCESS_VERSION,
            &[],
            written("/work/leak.docx")
        )
    );
    refused_with(&result, "grant_required");

    // Writes without their guard are refused before the machine hears of them.
    for (tool, arguments) in [
        (
            "write_docx",
            json!({"machine":"lab","path":"/work/report.docx","overwrite":true,
                "markdown":"# a","idempotency_key":"no-guard-report"}),
        ),
        (
            "edit_docx",
            json!({"machine":"lab","path":"/work/report.docx","old_xml":"a","new_xml":"b",
                "idempotency_key":"no-guard-edit-report"}),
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
            "read_docx",
            json!({"machine":"lab","path":"/work/report.docx"})
        ),
        broker(&admin, &mut calls, REMOTE_FILE_ACCESS_FIRST, &[], outline())
    );
    assert!(prepared.is_none());
    refused_with(&result, REFUSAL_MACHINE_UPDATE_REQUIRED);
    assert!(calls.try_recv().is_err(), "an older broker got a job");
}

/// A broker that speaks remote file access 3 (the Excel jobs, built before the Word ones) is
/// asked only its capabilities: every Word tool is refused `machine_update_required`, naming
/// `machine_update`, before anything it cannot parse is sent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_broker_that_speaks_version_3_is_never_sent_a_word_job() {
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
                version: REMOTE_FILE_ACCESS_XLSX,
                sandbox_levels: vec![GrantLevel::WorkspaceWrite],
            },
        );
    };
    for (tool, arguments) in [
        (
            "read_docx",
            json!({"machine":"lab","path":"/work/report.docx"}),
        ),
        (
            "write_docx",
            json!({"machine":"lab","path":"/work/new.docx","markdown":"# a",
                "idempotency_key":"v3-write"}),
        ),
        (
            "edit_docx",
            json!({"machine":"lab","path":"/work/report.docx","old_xml":"a","new_xml":"b",
                "expected_sha256":"c".repeat(64),"idempotency_key":"v3-edit"}),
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
            "{tool} reached a version 3 broker"
        );
    }
}
