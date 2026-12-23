//! Desktop Commander's strongest continuing complaint (.ai/machines/research/2026-10-17-desktop-commander-user-evidence.md
//! §5): a completed read left a Windows file that another writer could not replace. Here, in
//! one long-lived broker, every kind of read a file tool does (a bounded page, the whole file,
//! a line page, a whole-file checksum, a content search, and a refused read of a folder) is
//! followed at once by two checks on the file it read: nobody holds it (an open that shares
//! nothing succeeds only when no other handle on the file is open, whoever holds it and however
//! it shares), and it can be replaced atomically, as an editor or a build replaces it. The text
//! must come back with its own line endings.
#![cfg(windows)]

use super::*;
use std::os::windows::fs::OpenOptionsExt;

/// Reads per run: the ledger's acceptance asks for 1,000 cycles.
const CYCLES: usize = 1_000;

fn path_of(path: &Path) -> String {
    path.display().to_string()
}

fn body(cycle: usize) -> String {
    format!("line one {cycle}\r\nline two\r\nline three\r\n")
}

fn read(
    path: &Path,
    max_bytes: usize,
    start_line: Option<i64>,
    line_count: Option<u32>,
) -> RequestBody {
    RequestBody::FileRead(FileReadInput {
        path: path_of(path),
        offset: 0,
        max_bytes,
        start_line,
        line_count,
        read_as: Default::default(),
        range: None,
    })
}

/// Opens `target` sharing nothing: Windows refuses it with a sharing violation while any other
/// handle on the file is open, in this process or another.
fn nobody_holds(target: &Path) -> std::io::Result<()> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .share_mode(0)
        .open(target)
        .map(drop)
}

/// Replaces `target` the way an editor or a build does: a new file renamed over it
/// (`MoveFileExW` with `MOVEFILE_REPLACE_EXISTING`).
fn replace(target: &Path, text: &str) -> std::io::Result<()> {
    let next = target.with_extension("next");
    std::fs::write(&next, text)?;
    std::fs::rename(&next, target)
}

fn text_of(answer: BridgeResult<ResponseBody>, what: &str) -> String {
    match answer {
        Ok(ResponseBody::File(content)) => content.text.unwrap_or_default(),
        other => panic!("{what}: expected the file's text, got {other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_read_closes_its_file_so_another_writer_can_replace_it_at_once() {
    let directory = tempfile::tempdir().unwrap();
    let broker = open_broker(&directory, &[]);
    let root = dunce::canonicalize(directory.path()).unwrap();
    let files: Vec<PathBuf> = (0..4).map(|i| root.join(format!("f{i}.txt"))).collect();
    for file in &files {
        std::fs::write(file, body(0)).unwrap();
    }
    let folder = root.join("folder");
    std::fs::create_dir(&folder).unwrap();
    let search: FileSearchInput = serde_json::from_value(serde_json::json!({
        "path": path_of(&root),
        "pattern": "line two",
        "target": "contents",
    }))
    .unwrap();

    // What each file holds now: the body of the cycle that last replaced it.
    let mut held: Vec<String> = files.iter().map(|_| body(0)).collect();
    for cycle in 0..CYCLES {
        let which = cycle % files.len();
        let target = &files[which];
        let written = held[which].clone();
        match cycle % 6 {
            0 => {
                let text = text_of(broker.handle(read(target, 8, None, None)).await, "a page");
                assert_eq!(text, &written[..8], "cycle {cycle}: a bounded page");
            }
            1 => {
                let text = text_of(broker.handle(read(target, 24_576, None, None)).await, "all");
                assert_eq!(text, written, "cycle {cycle}: the whole file, CRLF kept");
            }
            2 => {
                let page = broker.handle(read(target, 24_576, Some(2), Some(1))).await;
                let text = text_of(page, "a line page");
                assert!(
                    text.contains("line two") && !text.contains("line one"),
                    "cycle {cycle}: the second line alone, got {text:?}"
                );
            }
            3 => {
                let info = broker
                    .handle(RequestBody::FileInfo(FileInfoInput {
                        path: path_of(target),
                        sha256: true,
                    }))
                    .await;
                assert!(info.is_ok(), "cycle {cycle}: a checksum: {info:?}");
            }
            4 => {
                let found = broker.handle(RequestBody::FileSearch(search.clone())).await;
                assert!(found.is_ok(), "cycle {cycle}: a content search: {found:?}");
            }
            _ => {
                let refused = broker.handle(read(&folder, 64, None, None)).await;
                assert!(
                    refused.is_err(),
                    "cycle {cycle}: a folder is not read: {refused:?}"
                );
            }
        }
        nobody_holds(target).unwrap_or_else(|error| {
            panic!("cycle {cycle}: the file is still held after its read: {error}")
        });
        held[which] = body(cycle + 1);
        replace(target, &held[which]).unwrap_or_else(|error| {
            panic!("cycle {cycle}: the file could not be replaced right after its read: {error}")
        });
    }
}
