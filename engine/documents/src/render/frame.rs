//! The render child's frames: one job in on stdin, one answer out on stdout, each the same
//! shape (pattern D3). A frame is the magic `DVG1`, a little-endian `u32` header length, the
//! header (JSON: a body and the named files that follow, each with its length), then those
//! files' bytes in the header's order, then the end of the stream.
//!
//! Every length is checked before anything is allocated by it: the header against
//! [`MAX_HEADER_BYTES`], the file count against [`MAX_FILES`], each file against
//! `MAX_DOCUMENT_BYTES`, and their sum against [`MAX_FRAME_FILE_BYTES`].

use std::collections::HashSet;
use std::io::{Read, Write};

use devagotchi_contracts::{BridgeError, BridgeResult, MAX_DOCUMENT_BYTES, REFUSAL_RENDER_FAILED};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};

/// The first four bytes of every frame (version 1 of this framing).
pub const MAGIC: [u8; 4] = *b"DVG1";
/// Largest frame header: 64 KiB. A job's header carries only the input the broker took from
/// one request, and a request is at most 64 KiB (`MAX_FRAME_BYTES`).
pub const MAX_HEADER_BYTES: u32 = 64 * 1024;
/// Most files one frame carries: the document, a source, and the images or PDFs a job names.
pub const MAX_FILES: usize = 32;
/// Most bytes all of one frame's files hold together: twice `MAX_DOCUMENT_BYTES`, so a job
/// can take a document and the sources it merges or embeds.
pub const MAX_FRAME_FILE_BYTES: u64 = 2 * MAX_DOCUMENT_BYTES;
/// Longest file name in a frame.
pub const MAX_NAME_CHARS: usize = 128;

/// One file a frame carries: its name in the job, and its length in bytes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Named {
    pub name: String,
    pub len: u64,
}

/// A frame's header: its body (a job or an answer) and the files after it.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Header<B> {
    body: B,
    files: Vec<Named>,
}

/// A frame as read: its body and its files, by name, in order.
pub type Frame<B> = (B, Vec<(String, Vec<u8>)>);

fn damaged(message: impl Into<String>) -> BridgeError {
    BridgeError::new(REFUSAL_RENDER_FAILED, message)
}

/// Writes one frame: `body` and `files`. Refused (as `invalid_request`) when it would break a
/// bound the reader checks, so a frame that is written can be read.
pub fn write<B: Serialize>(
    out: &mut impl Write,
    body: &B,
    files: &[(&str, &[u8])],
) -> std::io::Result<()> {
    let invalid = |message: String| std::io::Error::new(std::io::ErrorKind::InvalidInput, message);
    if files.len() > MAX_FILES {
        return Err(invalid(format!("at most {MAX_FILES} files in a frame")));
    }
    let header = Header {
        body,
        files: files
            .iter()
            .map(|(name, bytes)| Named {
                name: (*name).to_owned(),
                len: bytes.len() as u64,
            })
            .collect(),
    };
    let header = serde_json::to_vec(&header).map_err(std::io::Error::other)?;
    let length = u32::try_from(header.len())
        .ok()
        .filter(|length| *length <= MAX_HEADER_BYTES)
        .ok_or_else(|| {
            invalid(format!(
                "a frame header is at most {MAX_HEADER_BYTES} bytes"
            ))
        })?;
    out.write_all(&MAGIC)?;
    out.write_all(&length.to_le_bytes())?;
    out.write_all(&header)?;
    for (_, bytes) in files {
        out.write_all(bytes)?;
    }
    out.flush()
}

/// Reads one frame from `input`, which must end right after it. Every length is bounded
/// before it is allocated; a frame that breaks a bound or its own header is refused
/// `render_failed`, naming what was wrong.
pub fn read<B: DeserializeOwned>(input: &mut impl Read) -> BridgeResult<Frame<B>> {
    let mut prefix = [0u8; 8];
    input
        .read_exact(&mut prefix)
        .map_err(|error| damaged(format!("the frame has no prefix: {error}")))?;
    if prefix[..4] != MAGIC {
        return Err(damaged("the frame does not start with DVG1"));
    }
    let length = u32::from_le_bytes([prefix[4], prefix[5], prefix[6], prefix[7]]);
    if length > MAX_HEADER_BYTES {
        return Err(damaged(format!(
            "the frame header is {length} bytes; at most {MAX_HEADER_BYTES}"
        )));
    }
    let mut header = vec![0u8; length as usize];
    input
        .read_exact(&mut header)
        .map_err(|error| damaged(format!("the frame header is cut short: {error}")))?;
    let header: Header<B> = serde_json::from_slice(&header)
        .map_err(|error| damaged(format!("the frame header is not a job: {error}")))?;
    if header.files.len() > MAX_FILES {
        return Err(damaged(format!(
            "the frame names {} files; at most {MAX_FILES}",
            header.files.len()
        )));
    }
    let mut names = HashSet::new();
    let mut total = 0u64;
    for file in &header.files {
        if file.name.is_empty()
            || file.name.chars().count() > MAX_NAME_CHARS
            || !names.insert(file.name.as_str())
        {
            return Err(damaged(format!(
                "the frame's file name {:?} is empty, longer than {MAX_NAME_CHARS} characters, or repeated",
                file.name
            )));
        }
        if file.len > MAX_DOCUMENT_BYTES {
            return Err(damaged(format!(
                "the frame's file {} is {} bytes; at most {MAX_DOCUMENT_BYTES}",
                file.name, file.len
            )));
        }
        total = total.saturating_add(file.len);
    }
    if total > MAX_FRAME_FILE_BYTES {
        return Err(damaged(format!(
            "the frame's files hold {total} bytes; at most {MAX_FRAME_FILE_BYTES}"
        )));
    }
    let mut files = Vec::with_capacity(header.files.len());
    for file in header.files {
        // Bounded above: at most MAX_DOCUMENT_BYTES each, MAX_FRAME_FILE_BYTES in all.
        let mut bytes = vec![0u8; file.len as usize];
        input.read_exact(&mut bytes).map_err(|error| {
            damaged(format!(
                "the frame's file {} is cut short: {error}",
                file.name
            ))
        })?;
        files.push((file.name, bytes));
    }
    let mut past = [0u8; 1];
    match input.read(&mut past) {
        Ok(0) => Ok((header.body, files)),
        Ok(_) => Err(damaged("the frame has bytes after its last file")),
        Err(error) => Err(damaged(format!(
            "the frame's end could not be read: {error}"
        ))),
    }
}
