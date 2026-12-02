use super::*;
use serde_json::json;

fn read(path: &str, offset: i64, max_bytes: usize) -> FileStep {
    FileStep::Read {
        input: FileReadInput {
            path: path.into(),
            offset,
            max_bytes,
            start_line: None,
            line_count: None,
        },
    }
}
fn invocation(intent: FileIntent) -> FileInvocation {
    FileInvocation {
        key: "one-intent".into(),
        intent,
    }
}

#[test]
fn a_batch_binds_every_path_and_its_first_page_bound() {
    let call = invocation(FileIntent::Batch {
        paths: vec!["/work/a".into(), "/work/b".into()],
        max_bytes: 100,
    });
    call.validate().unwrap();
    assert_eq!(call.max_pages(), 2);
    assert_eq!(call.action(), GrantAction::FileRead);
    for path in ["/work/a", "/work/b"] {
        call.request_for(&read(path, 0, 100)).unwrap();
    }
    for step in [
        read("/secret", 0, 100),
        read("/work/a", 1, 100),
        read("/work/a", 0, 101),
        FileStep::Operation {},
    ] {
        assert_eq!(
            call.request_for(&step).unwrap_err().code,
            "authority_mismatch"
        );
    }
    assert!(
        invocation(FileIntent::Batch {
            paths: vec![],
            max_bytes: 100
        })
        .validate()
        .is_err()
    );
    assert!(
        invocation(FileIntent::Batch {
            paths: vec!["/a".into(); MAX_FILE_BATCH + 1],
            max_bytes: 100
        })
        .validate()
        .is_err()
    );
}

#[test]
fn image_pages_keep_one_path_and_cannot_cross_the_image_byte_limit() {
    let call = invocation(FileIntent::Image {
        path: "/work/image".into(),
    });
    let FileOperation::Read(last) = call
        .request_for(&read(
            "/work/image",
            MAX_IMAGE_BYTES as i64 - 7,
            MAX_FILE_READ_BYTES,
        ))
        .unwrap()
    else {
        panic!()
    };
    assert_eq!(last.max_bytes, 7);
    for step in [
        read("/other", 0, MAX_FILE_READ_BYTES),
        read("/work/image", -1, MAX_FILE_READ_BYTES),
        read("/work/image", MAX_IMAGE_BYTES as i64, MAX_FILE_READ_BYTES),
        read("/work/image", 0, MAX_FILE_READ_BYTES + 1),
    ] {
        assert_eq!(
            call.request_for(&step).unwrap_err().code,
            "authority_mismatch"
        );
    }
    let FileStep::Read { mut input } = read("/work/image", 0, MAX_FILE_READ_BYTES) else {
        panic!()
    };
    input.start_line = Some(1);
    assert!(call.request_for(&FileStep::Read { input }).is_err());
}

#[test]
fn account_mutations_need_explicit_content_or_absence_guards() {
    let mut write: FileWriteInput =
        serde_json::from_value(json!({"path":"/work/a","text":"new"})).unwrap();
    assert_eq!(
        FileOperation::Write(write.clone())
            .require_guard()
            .unwrap_err()
            .code,
        "file_guard_required"
    );
    write.mode = WriteMode::Create;
    FileOperation::Write(write.clone()).require_guard().unwrap();
    write.mode = WriteMode::Append;
    write.expected_sha256 = Some("a".repeat(64));
    FileOperation::Write(write.clone()).require_guard().unwrap();
    write.expected_sha256 = Some("page hash".into());
    assert!(FileOperation::Write(write).require_guard().is_err());
    let mut moved: FileMoveInput =
        serde_json::from_value(json!({"source":"/a","destination":"/b"})).unwrap();
    assert!(FileOperation::Move(moved.clone()).require_guard().is_err());
    moved.expected_sha256 = Some("b".repeat(64));
    FileOperation::Move(moved.clone()).require_guard().unwrap();
    // Overwriting would replace a destination nobody guarded (review of #291, finding 4).
    moved.overwrite = true;
    assert_eq!(
        FileOperation::Move(moved).require_guard().unwrap_err().code,
        "file_guard_required"
    );
    assert!(
        FileOperation::Delete(FileDeleteInput {
            path: "/a".into(),
            expected_sha256: "".into()
        })
        .require_guard()
        .is_err()
    );
}

#[test]
fn ordinary_intent_cannot_be_replaced_by_a_page_or_another_operation() {
    let call = invocation(FileIntent::Operation {
        operation: FileOperation::Info(FileInfoInput {
            path: "/a".into(),
            sha256: true,
        }),
    });
    let FileOperation::Info(info) = call.request_for(&FileStep::Operation {}).unwrap() else {
        panic!()
    };
    assert!(info.sha256);
    assert!(
        call.request_for(&read("/a", 0, MAX_FILE_READ_BYTES))
            .is_err()
    );
    assert!(FileOperation::from_request(RequestBody::ConfigGet(ConfigGetInput {})).is_err());
}

#[test]
fn invocation_keys_and_wire_shapes_refuse_ambiguous_input() {
    let mut call = invocation(FileIntent::Image { path: "/a".into() });
    for key in [
        String::new(),
        "x".repeat(MAX_OPERATION_KEY_BYTES + 1),
        "line\nbreak".into(),
    ] {
        call.key = key;
        assert!(call.validate().is_err());
    }
    assert!(
        serde_json::from_value::<FileDeleteInput>(
            json!({"path":"/a","expected_sha256":"a".repeat(64),"recursive":true})
        )
        .is_err()
    );
    assert!(
        serde_json::from_value::<FileIntent>(
            json!({"kind":"image","path":"/a","paths":["/secret"]})
        )
        .is_err()
    );
    let info: FileInfoInput = serde_json::from_value(json!({"path":"/a"})).unwrap();
    assert!(!info.sha256);
}

// Remote file access 2: document jobs and search sessions (the documents plan's DOC6, P13).

fn operation<T: serde::de::DeserializeOwned>(value: serde_json::Value) -> T {
    serde_json::from_value(value).unwrap()
}
fn pdf_read(image: bool) -> FileOperation {
    let mut input = json!({"path":"/work/a.pdf"});
    if image {
        input["page_image"] = json!({"page":1,"into":"/work/page.png"});
    }
    FileOperation::PdfRead(operation(input))
}
fn pdf_write(source: bool) -> FileOperation {
    FileOperation::PdfWrite(operation(if source {
        json!({"path":"/work/out.pdf","source_path":"/work/notes.md"})
    } else {
        json!({"path":"/work/out.pdf","markdown":"# Notes\n\n![chart](chart.png)"})
    }))
}
fn pdf_edit(output: Option<&str>) -> FileOperation {
    let mut input = json!({"path":"/work/a.pdf","expected_sha256":"a".repeat(64),"operations":[
        {"op":"delete","pages":[1]},
        {"op":"insert","at":1,"source_path":"/work/inserted.pdf"},
        {"op":"insert","at":2,"markdown":"# Inserted"},
        {"op":"rotate","pages":[1],"degrees":90},
        {"op":"merge","source_path":"/work/merged.pdf"}
    ]});
    if let Some(output) = output {
        input["output_path"] = json!(output);
    }
    FileOperation::PdfEdit(operation(input))
}
fn sessions() -> [FileOperation; 4] {
    [
        FileOperation::SearchStart(operation(json!({"path":"/work","pattern":"TODO"}))),
        FileOperation::SearchRead(operation(json!({"search_id":"s1"}))),
        FileOperation::SearchStop(operation(json!({"search_id":"s1"}))),
        FileOperation::SearchList(SearchListInput::default()),
    ]
}

#[test]
fn every_path_a_document_job_names_is_declared() {
    assert_eq!(pdf_read(false).paths(), ["/work/a.pdf"]);
    // The page image is a new file the job writes.
    assert_eq!(pdf_read(true).paths(), ["/work/a.pdf", "/work/page.png"]);
    // Inline markdown names its images only inside its text: the broker names those
    // (`Scope::project`); a markdown file is declared, and its images found the same way.
    assert_eq!(pdf_write(false).paths(), ["/work/out.pdf"]);
    assert_eq!(pdf_write(true).paths(), ["/work/out.pdf", "/work/notes.md"]);
    // Every PDF inserted or merged, in order, and where the result goes.
    assert_eq!(
        pdf_edit(None).paths(),
        ["/work/a.pdf", "/work/inserted.pdf", "/work/merged.pdf"]
    );
    assert_eq!(
        pdf_edit(Some("/work/b.pdf")).paths(),
        [
            "/work/a.pdf",
            "/work/b.pdf",
            "/work/inserted.pdf",
            "/work/merged.pdf"
        ]
    );
}

#[test]
fn a_session_names_its_root_when_it_starts_and_the_broker_names_it_after() {
    let [start, read, stop, list] = sessions();
    assert_eq!(start.paths(), ["/work"]);
    // A session's later steps name only its ID; the broker adds the root it searches.
    for step in [&read, &stop, &list] {
        assert!(step.paths().is_empty(), "{step:?}");
    }
    for step in [start, read, stop, list] {
        assert_eq!(step.action(), GrantAction::FileRead, "{step:?}");
        step.require_guard().unwrap();
        assert_eq!(step.version(), REMOTE_FILE_ACCESS_JOBS);
        assert!(step.held_for().is_zero());
    }
}

#[test]
fn the_caller_a_tool_call_names_never_reaches_the_invocation() {
    let caller = Caller::hub("someone", "client");
    let requests = [
        RequestBody::SearchStart(SearchStartInput {
            caller: Some(caller.clone()),
            ..operation(json!({"path":"/work","pattern":"x"}))
        }),
        RequestBody::SearchRead(SearchReadInput {
            caller: Some(caller.clone()),
            ..operation(json!({"search_id":"s1"}))
        }),
        RequestBody::SearchStop(SearchStopInput {
            caller: Some(caller.clone()),
            ..operation(json!({"search_id":"s1"}))
        }),
        RequestBody::SearchList(SearchListInput {
            caller: Some(caller),
        }),
    ];
    for request in requests {
        let operation = FileOperation::from_request(request).unwrap();
        assert!(
            !serde_json::to_string(&operation)
                .unwrap()
                .contains("someone"),
            "{operation:?}"
        );
    }
}

#[test]
fn document_writes_need_a_guard_and_a_page_image_writes() {
    assert_eq!(pdf_read(false).action(), GrantAction::FileRead);
    assert_eq!(pdf_read(true).action(), GrantAction::FileWrite);
    assert_eq!(pdf_write(false).action(), GrantAction::FileWrite);
    assert_eq!(pdf_edit(None).action(), GrantAction::FileWrite);
    for guarded in [
        pdf_read(true),
        pdf_write(false),
        pdf_edit(None),
        pdf_edit(Some("/work/b.pdf")),
    ] {
        guarded.require_guard().unwrap();
    }
    let unguarded = |value: serde_json::Value, edit: bool| {
        let operation = if edit {
            FileOperation::PdfEdit(operation(value))
        } else {
            FileOperation::PdfWrite(operation(value))
        };
        assert_eq!(
            operation.require_guard().unwrap_err().code,
            "file_guard_required",
            "{operation:?}"
        );
    };
    // Replacing a file needs the checksum it was read at, and a whole one.
    unguarded(
        json!({"path":"/w/a.pdf","markdown":"x","overwrite":true}),
        false,
    );
    unguarded(
        json!({"path":"/w/a.pdf","markdown":"x","overwrite":true,"expected_sha256":"part"}),
        false,
    );
    FileOperation::PdfWrite(operation(
        json!({"path":"/w/a.pdf","markdown":"x","overwrite":true,"expected_sha256":"b".repeat(64)}),
    ))
    .require_guard()
    .unwrap();
    // In place, only with the checksum of the PDF that was read.
    let rotate = json!([{"op":"rotate","pages":[1],"degrees":90}]);
    unguarded(json!({"path":"/w/a.pdf","operations":rotate}), true);
    // Into output_path, never over a file nobody guarded.
    unguarded(
        json!({"path":"/w/a.pdf","output_path":"/w/b.pdf","overwrite":true,"operations":rotate}),
        true,
    );
    FileOperation::PdfEdit(operation(
        json!({"path":"/w/a.pdf","output_path":"/w/b.pdf","operations":rotate}),
    ))
    .require_guard()
    .unwrap();
}

#[test]
fn only_a_broker_that_speaks_version_2_is_sent_a_job_and_a_job_holds_for_its_deadline() {
    const { assert!(REMOTE_FILE_ACCESS_FIRST < REMOTE_FILE_ACCESS_JOBS) };
    const { assert!(REMOTE_FILE_ACCESS_JOBS < REMOTE_FILE_ACCESS_XLSX) };
    assert_eq!(REMOTE_FILE_ACCESS_VERSION, REMOTE_FILE_ACCESS_XLSX);
    let read = invocation(FileIntent::Operation {
        operation: FileOperation::Read(serde_json::from_value(json!({"path":"/a"})).unwrap()),
    });
    assert_eq!(read.version(), REMOTE_FILE_ACCESS_FIRST);
    assert!(read.held_for().is_zero());
    assert_eq!(
        invocation(FileIntent::Image { path: "/a".into() }).version(),
        REMOTE_FILE_ACCESS_FIRST
    );
    let job = invocation(FileIntent::Operation {
        operation: pdf_write(false),
    });
    job.validate().unwrap();
    assert_eq!(job.version(), REMOTE_FILE_ACCESS_JOBS);
    assert_eq!(
        job.held_for(),
        std::time::Duration::from_millis(DEFAULT_RENDER_DEADLINE_MS)
    );
    job.request_for(&FileStep::Operation {}).unwrap();
    // Every hop waits for what the execution holds for, and nothing longer for the rest.
    let authority = GrantAuthority {
        binding: GrantBinding {
            origin: GrantOrigin {
                hub: "a".repeat(64),
                machine: "m".into(),
                generation: "g".into(),
            },
            account: "owner".into(),
            principal: "owner".into(),
            admission_id: "admission".into(),
            grant_id: "grant".into(),
            grant_version: 1,
            operation_key: "one-intent".into(),
            input_sha256: "c".repeat(64),
            effective: GrantItem {
                capability: GrantCapability::FileWrite,
                sandbox_level: GrantLevel::Unsandboxed,
                selector: Default::default(),
            },
            lease_sha256: None,
        },
        issued_at: 1,
        expires_at: 2,
    };
    let execute = RemoteRequest::ExecuteFiles {
        authority,
        client: "client".into(),
        invocation: job.clone(),
        step: FileStep::Operation {},
    };
    assert_eq!(execute.held_for(), job.held_for());
    assert!(RemoteRequest::FileCapabilities {}.held_for().is_zero());
    // The wire names the job by its method, and reads back as it was sent.
    let wire = serde_json::to_value(&job).unwrap();
    assert_eq!(wire["intent"]["operation"]["method"], "pdf_write");
    let back: FileInvocation = serde_json::from_value(wire).unwrap();
    assert_eq!(back.paths(), job.paths());
}

// The Excel jobs are remote file access 3 (the documents plan's DOC3, pattern D10).

#[test]
fn an_excel_job_declares_its_paths_and_needs_its_guard() {
    let read = FileOperation::XlsxRead(operation(json!({"path":"/work/a.xlsx","range":"S!A1"})));
    let write = |input: serde_json::Value| FileOperation::XlsxWrite(operation(input));
    let edit = |input: serde_json::Value| FileOperation::XlsxEdit(operation(input));
    assert_eq!(read.paths(), ["/work/a.xlsx"]);
    assert_eq!(read.action(), GrantAction::FileRead);
    read.require_guard().unwrap();
    let from_csv = write(json!({"path":"/work/b.xlsx","source_path":"/work/rows.csv"}));
    assert_eq!(from_csv.paths(), ["/work/b.xlsx", "/work/rows.csv"]);
    assert_eq!(from_csv.action(), GrantAction::FileWrite);
    from_csv.require_guard().unwrap();
    let into = edit(
        json!({"path":"/work/a.xlsx","range":"S!B2","rows":[[1, "x", null, true]],
        "output_path":"/work/c.xlsx"}),
    );
    assert_eq!(into.paths(), ["/work/a.xlsx", "/work/c.xlsx"]);
    into.require_guard().unwrap();
    for operation in [&read, &from_csv, &into] {
        // A broker that speaks 2 (the PDF jobs) cannot read an Excel job: it needs 3.
        assert_eq!(operation.version(), REMOTE_FILE_ACCESS_XLSX);
        assert_eq!(
            operation.held_for(),
            std::time::Duration::from_millis(DEFAULT_RENDER_DEADLINE_MS)
        );
    }
    let a = "a".repeat(64);
    edit(json!({"path":"/w/a.xlsx","range":"S","rows":[[1]],"expected_sha256":a}))
        .require_guard()
        .unwrap();
    write(json!({"path":"/w/a.xlsx","overwrite":true,"expected_sha256":a}))
        .require_guard()
        .unwrap();
    for unguarded in [
        // In place without the checksum of what was read; into a file it would overwrite;
        // replacing a workbook without its checksum, or with part of one.
        edit(json!({"path":"/w/a.xlsx","range":"S","rows":[[1]]})),
        edit(
            json!({"path":"/w/a.xlsx","range":"S","rows":[[1]],"output_path":"/w/b.xlsx","overwrite":true}),
        ),
        write(json!({"path":"/w/a.xlsx","overwrite":true})),
        write(json!({"path":"/w/a.xlsx","overwrite":true,"expected_sha256":"part"})),
    ] {
        let refused = unguarded.require_guard().unwrap_err();
        assert_eq!(refused.code, "file_guard_required", "{unguarded:?}");
        assert!(refused.message.contains("read_xlsx"), "{refused}");
    }
    // The request reads back as it was sent, cells and all.
    let back = into.clone().request();
    assert_eq!(
        FileOperation::from_request(back).unwrap().paths(),
        into.paths()
    );
}
