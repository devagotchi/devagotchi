//! The copy loop: read a chunk from the source, write it to the destination, until the source's
//! end, hashing what passes; the last write carries the hash. Each chunk is a file request of
//! its own, routed and granted as any is, with its own retry key so a retried copy never commits
//! twice.

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use devagotchi_contracts::{
    BridgeError, BridgeResult, ChunkReadInput, ChunkWriteInput, MAX_CHUNK_BYTES, RequestBody,
    ResponseBody,
};
use rmcp::{RoleServer, service::RequestContext};
use sha2::{Digest, Sha256};

use super::model::{FileCopied, FileCopyInput};
use crate::clients::mcp::{FileRetryKey, Hub};
use crate::identity::Subject;

/// The transfer's id, from the copy's retry key (so a retried copy reuses its part file) or at
/// random: `[a-z0-9-]`, as a part file's name takes it.
pub fn transfer_id(key: Option<&str>) -> String {
    let seed = match key {
        Some(key) => Sha256::digest(key.as_bytes()).to_vec(),
        None => crate::engine::system::random::<16>().to_vec(),
    };
    format!("copy-{}", hex::encode(&seed[..12]))
}

impl Hub {
    /// Copy `input.from_path` on `input.from_machine` to `input.to_path` on `input.to_machine`.
    pub(crate) async fn copy_file(
        &self,
        subject: &Subject,
        input: &FileCopyInput,
        context: &RequestContext<RoleServer>,
    ) -> BridgeResult<FileCopied> {
        let started = std::time::Instant::now();
        let transfer = transfer_id(input.idempotency_key.as_deref());
        let mut hasher = Sha256::new();
        let mut offset = 0u64;
        let mut identity = None;
        loop {
            let read = RequestBody::FileChunkRead(ChunkReadInput {
                path: input.from_path.clone(),
                offset,
                max_bytes: MAX_CHUNK_BYTES,
                identity: identity.clone(),
            });
            let chunk = match self
                .ask(subject, "file_copy", &input.from_machine, read, context)
                .await
                .map_err(|rmcp::Json(error)| error)?
            {
                ResponseBody::Chunk(chunk) => chunk,
                other => return Err(devagotchi_mcp::unexpected("chunk", &other)),
            };
            identity = chunk.identity.clone();
            let bytes = BASE64.decode(&chunk.bytes_base64).map_err(|_| {
                BridgeError::new(
                    "internal_error",
                    "the source answered a chunk that is not base64",
                )
            })?;
            if bytes.is_empty() && !chunk.eof {
                return Err(BridgeError::new(
                    "internal_error",
                    "the source answered an empty chunk before its end",
                ));
            }
            hasher.update(&bytes);
            let sha256 = chunk.eof.then(|| hex::encode(hasher.clone().finalize()));
            let write = RequestBody::FileChunkWrite(ChunkWriteInput {
                path: input.to_path.clone(),
                transfer: transfer.clone(),
                offset,
                bytes_base64: chunk.bytes_base64,
                expected_sha256: input.expected_sha256.clone(),
                create_dirs: input.create_dirs,
                sha256: sha256.clone(),
            });
            // Each chunk its own retry key: a retried copy replays what landed, never twice.
            let mut chunked = context.clone();
            chunked
                .extensions
                .insert(FileRetryKey(Some(format!("{transfer}:{offset}"))));
            let written = match self
                .ask(subject, "file_copy", &input.to_machine, write, &chunked)
                .await
                .map_err(|rmcp::Json(error)| error)?
            {
                ResponseBody::ChunkWritten(written) => written,
                other => return Err(devagotchi_mcp::unexpected("chunk_written", &other)),
            };
            offset += bytes.len() as u64;
            if let Some(done) = written.done {
                return Ok(FileCopied {
                    path: done.path,
                    size: done.size,
                    sha256: done.sha256,
                    created: done.created,
                    ms: started.elapsed().as_millis() as u64,
                });
            }
            if chunk.eof {
                return Err(BridgeError::new(
                    "internal_error",
                    "the destination took the last chunk without moving the file into place",
                ));
            }
        }
    }
}
