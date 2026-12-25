//! A file moved whole in chunks: read in 512 KiB pieces and written back to another path, byte for
//! byte, with the part file gone; every refusal leaves the target as it was.

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use devagotchi_contracts::{ChunkReadInput, ChunkWriteInput, MAX_CHUNK_BYTES};
use sha2::{Digest, Sha256};

use crate::broker::ExecPolicy;
use crate::files::Scope;

/// A workspace as the broker holds one: its canonical path (Windows' temporary folder may be a
/// short name).
fn workspace() -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let root = dunce::canonicalize(dir.path()).unwrap();
    (dir, root)
}

fn scope(root: &std::path::Path) -> Scope<'_> {
    Scope {
        workspace: root,
        policy: ExecPolicy::Granted,
        authority: None,
    }
}

/// Bytes no text check mistakes for text, `len` long.
fn bytes(len: usize) -> Vec<u8> {
    (0..len).map(|n| (n * 7 % 251) as u8).collect()
}

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn write(
    path: &str,
    transfer: &str,
    offset: u64,
    chunk: &[u8],
    last: Option<&str>,
) -> ChunkWriteInput {
    ChunkWriteInput {
        path: path.into(),
        transfer: transfer.into(),
        offset,
        bytes_base64: BASE64.encode(chunk),
        expected_sha256: None,
        create_dirs: true,
        sha256: last.map(str::to_owned),
    }
}

fn parts(dir: &std::path::Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.starts_with(".devagotchi-part-"))
        .collect()
}

#[test]
fn a_file_read_and_written_in_chunks_arrives_whole_and_the_part_file_goes() {
    let (_dir, root) = workspace();
    let source = bytes(2 * MAX_CHUNK_BYTES + 12_345);
    std::fs::write(root.join("build.tar"), &source).unwrap();
    let files = scope(&root);
    let mut read = Vec::new();
    let mut identity = None;
    loop {
        let chunk = files
            .chunk_read(ChunkReadInput {
                path: "build.tar".into(),
                offset: read.len() as u64,
                max_bytes: MAX_CHUNK_BYTES,
                identity: identity.clone(),
            })
            .unwrap();
        identity = chunk.identity.clone();
        read.extend(BASE64.decode(&chunk.bytes_base64).unwrap());
        if chunk.eof {
            assert_eq!(chunk.size, source.len() as u64);
            break;
        }
    }
    assert_eq!(read, source);
    let whole = sha(&source);
    let pieces: Vec<&[u8]> = source.chunks(MAX_CHUNK_BYTES).collect();
    let mut offset = 0u64;
    for (n, piece) in pieces.iter().enumerate() {
        let last = (n + 1 == pieces.len()).then_some(whole.as_str());
        let written = files
            .chunk_write(write("out/copy.tar", "copy-0001", offset, piece, last))
            .unwrap();
        offset += piece.len() as u64;
        assert_eq!(written.received, offset);
        assert_eq!(written.done.is_some(), last.is_some());
        if let Some(done) = written.done {
            assert_eq!(
                (done.size, done.sha256.as_str(), done.created),
                (offset, whole.as_str(), true)
            );
        }
    }
    assert_eq!(std::fs::read(root.join("out/copy.tar")).unwrap(), source);
    assert!(parts(&root.join("out")).is_empty(), "the part file is gone");
}

#[test]
fn a_wrong_checksum_writes_nothing_and_a_gap_is_refused() {
    let (_dir, root) = workspace();
    let files = scope(&root);
    let data = bytes(1000);
    files
        .chunk_write(write("a.bin", "gap-00001", 0, &data[..500], None))
        .unwrap();
    let gap = files
        .chunk_write(write("a.bin", "gap-00001", 600, &data[600..], None))
        .unwrap_err();
    assert_eq!(gap.code, "chunk_out_of_order", "{}", gap.message);
    assert!(gap.message.contains("offset 500"), "{}", gap.message);
    let wrong = files
        .chunk_write(write(
            "a.bin",
            "gap-00001",
            500,
            &data[500..],
            Some(&"0".repeat(64)),
        ))
        .unwrap_err();
    assert_eq!(wrong.code, "checksum_mismatch");
    assert!(!root.join("a.bin").exists(), "nothing at the target");
    assert!(parts(&root).is_empty(), "the part file is removed");
    let unknown = files
        .chunk_write(write("a.bin", "gap-00001", 500, &data[500..], None))
        .unwrap_err();
    assert_eq!(unknown.code, "transfer_unknown");
}

#[test]
fn a_file_there_is_replaced_only_with_its_checksum() {
    let (_dir, root) = workspace();
    let files = scope(&root);
    std::fs::write(root.join("t.bin"), b"old").unwrap();
    let new = bytes(64);
    let refused = files
        .chunk_write(write("t.bin", "rep-00001", 0, &new, Some(&sha(&new))))
        .unwrap_err();
    assert_eq!(refused.code, "already_exists");
    let mut wrong = write("t.bin", "rep-00001", 0, &new, Some(&sha(&new)));
    wrong.expected_sha256 = Some(sha(b"not it"));
    assert_eq!(
        files.chunk_write(wrong).unwrap_err().code,
        "changed_since_read"
    );
    assert_eq!(std::fs::read(root.join("t.bin")).unwrap(), b"old");
    let mut right = write("t.bin", "rep-00001", 0, &new, Some(&sha(&new)));
    right.expected_sha256 = Some(sha(b"old"));
    let done = files.chunk_write(right).unwrap().done.unwrap();
    assert!(!done.created);
    assert_eq!(std::fs::read(root.join("t.bin")).unwrap(), new);
}

#[test]
fn a_file_replaced_between_chunks_is_refused_and_bounds_hold() {
    let (_dir, root) = workspace();
    let files = scope(&root);
    std::fs::write(root.join("f.bin"), bytes(4096)).unwrap();
    let first = files
        .chunk_read(ChunkReadInput {
            path: "f.bin".into(),
            offset: 0,
            max_bytes: 1024,
            identity: None,
        })
        .unwrap();
    assert!(!first.eof && first.identity.is_some());
    // A copy's chunks are a round trip apart: past one timestamp tick (`version`). Linux may
    // give the new file the freed inode; its times still differ.
    std::thread::sleep(std::time::Duration::from_millis(50));
    std::fs::remove_file(root.join("f.bin")).unwrap();
    std::fs::write(root.join("f.bin"), bytes(4096)).unwrap();
    let next = files
        .chunk_read(ChunkReadInput {
            path: "f.bin".into(),
            offset: 1024,
            max_bytes: 1024,
            identity: first.identity,
        })
        .unwrap_err();
    assert_eq!(next.code, "changed_since_read");
    // Rewritten in place, the same size and the same file object.
    let again = files
        .chunk_read(ChunkReadInput {
            path: "f.bin".into(),
            offset: 0,
            max_bytes: 1024,
            identity: None,
        })
        .unwrap();
    std::thread::sleep(std::time::Duration::from_millis(50));
    std::fs::write(root.join("f.bin"), bytes(4096)).unwrap();
    let rewritten = files
        .chunk_read(ChunkReadInput {
            path: "f.bin".into(),
            offset: 1024,
            max_bytes: 1024,
            identity: again.identity,
        })
        .unwrap_err();
    assert_eq!(rewritten.code, "changed_since_read");
    let big = files
        .chunk_read(ChunkReadInput {
            path: "f.bin".into(),
            offset: 0,
            max_bytes: MAX_CHUNK_BYTES + 1,
            identity: None,
        })
        .unwrap_err();
    assert_eq!(big.code, "invalid_request");
    assert_eq!(
        files
            .chunk_write(write("x.bin", "BAD id", 0, b"x", None))
            .unwrap_err()
            .code,
        "invalid_request"
    );
    let outside = files
        .chunk_write(write("../escape.bin", "out-00001", 0, b"x", None))
        .unwrap_err();
    assert_eq!(
        outside.code, "path_outside_workspace",
        "{}",
        outside.message
    );
}
