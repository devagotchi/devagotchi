//! The root helper's socket (root steps, C6): the one endpoint here between two users. The
//! helper, as root, serves one other account, the broker's; the broker talks to it only when the
//! socket and its directory belong to root (`owner`) and root answers on it. Every other
//! endpoint in this crate is one user's. Trust does not rest on this socket: the helper believes
//! a step only by the hub's signature. The socket only keeps everyone else from asking.

use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::Duration;

use devagotchi_contracts::*;
use tokio::net::{UnixListener, UnixStream};

use super::{
    IO_TIMEOUT, MAX_RESPONSE_BYTES, current_uid, io_error, read_frame_within, write_frame,
};

fn refused(code: &str, message: impl Into<String>) -> BridgeError {
    BridgeError::new(code, message)
}

/// The helper's listening socket, served to one peer account.
pub struct HelperListener {
    listener: UnixListener,
    peer_uid: u32,
    socket: PathBuf,
    identity: (u64, u64),
}

/// Bind the helper's socket at `socket` for the account `peer_uid` (group `peer_gid`). Its
/// directory, made if missing, is this process's own with mode 0750 and the peer's group, and
/// is no link; the socket is mode 0660 with the peer's group. A socket left by an earlier run
/// is replaced only when nothing answers on it.
pub async fn bind_helper(
    socket: &Path,
    peer_uid: u32,
    peer_gid: u32,
) -> BridgeResult<HelperListener> {
    let directory = socket
        .parent()
        .filter(|_| socket.is_absolute())
        .ok_or_else(|| refused("socket_path", "the helper's socket path must be absolute"))?;
    match std::fs::symlink_metadata(directory) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => std::fs::DirBuilder::new()
            .mode(0o750)
            .create(directory)
            .map_err(io_error)?,
        Err(error) => return Err(io_error(error)),
        Ok(found) if !found.is_dir() || found.uid() != current_uid() => {
            return Err(refused(
                "socket_directory",
                "the helper's socket directory must be a directory of its own",
            ));
        }
        Ok(_) => {}
    }
    std::os::unix::fs::chown(directory, None, Some(peer_gid)).map_err(io_error)?;
    std::fs::set_permissions(directory, std::fs::Permissions::from_mode(0o750))
        .map_err(io_error)?;
    match std::fs::symlink_metadata(socket) {
        Ok(found) if found.file_type().is_socket() && found.uid() == current_uid() => {
            if tokio::time::timeout(Duration::from_secs(1), UnixStream::connect(socket))
                .await
                .is_ok_and(|connected| connected.is_ok())
            {
                return Err(refused(
                    "socket_in_use",
                    "another root helper answers on this socket",
                ));
            }
            std::fs::remove_file(socket).map_err(io_error)?;
        }
        Ok(_) => {
            return Err(refused(
                "socket_collision",
                "something other than this helper's socket is at its path",
            ));
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(io_error(error)),
    }
    let listener = UnixListener::bind(socket).map_err(io_error)?;
    std::os::unix::fs::chown(socket, None, Some(peer_gid)).map_err(io_error)?;
    std::fs::set_permissions(socket, std::fs::Permissions::from_mode(0o660)).map_err(io_error)?;
    let bound = std::fs::symlink_metadata(socket).map_err(io_error)?;
    Ok(HelperListener {
        listener,
        peer_uid,
        socket: socket.to_path_buf(),
        identity: (bound.dev(), bound.ino()),
    })
}

impl HelperListener {
    /// The next connection from the peer account; one from any other account is closed and
    /// answered with `peer_identity`.
    pub async fn accept(&self) -> BridgeResult<UnixStream> {
        let (stream, _) = self.listener.accept().await.map_err(io_error)?;
        let uid = stream.peer_cred().map_err(io_error)?.uid();
        if uid != self.peer_uid {
            return Err(refused(
                "peer_identity",
                format!("uid {uid} is not the account this helper serves"),
            ));
        }
        Ok(stream)
    }
}

impl Drop for HelperListener {
    fn drop(&mut self) {
        if let Ok(found) = std::fs::symlink_metadata(&self.socket) {
            if found.file_type().is_socket() && (found.dev(), found.ino()) == self.identity {
                let _ = std::fs::remove_file(&self.socket);
            }
        }
    }
}

/// Read the broker's request on an accepted connection.
pub async fn read_helper_request(stream: &mut UnixStream) -> BridgeResult<RootHelperRequest> {
    let bytes = read_frame_within(stream, MAX_FRAME_BYTES, IO_TIMEOUT).await?;
    serde_json::from_slice(&bytes).map_err(|e| refused("invalid_request", e.to_string()))
}

/// Answer it.
pub async fn write_helper_response(
    stream: &mut UnixStream,
    response: &RootHelperResponse,
) -> BridgeResult<()> {
    let bytes = serde_json::to_vec(response).map_err(|e| refused("serialize", e.to_string()))?;
    write_frame(stream, &bytes, MAX_RESPONSE_BYTES).await
}

/// Ask the root helper at `socket`, which `owner` (root, 0, outside tests) must own and serve:
/// the socket's directory belongs to `owner` and no one else may write in it, the socket
/// belongs to `owner` and is closed to others, and the process answering runs as `owner`. A
/// run's request is held as long as its own wait.
pub async fn helper_request(
    socket: &Path,
    owner: u32,
    request: &RootHelperRequest,
) -> BridgeResult<RootHelperResponse> {
    let missing = |why: &str| refused("root_helper_missing", why.to_string());
    let directory = socket
        .parent()
        .filter(|_| socket.is_absolute())
        .ok_or_else(|| missing("the root helper's socket path is not absolute"))?;
    let place = std::fs::symlink_metadata(directory)
        .map_err(|_| missing("no root helper's socket directory"))?;
    if !place.is_dir() || place.uid() != owner || place.mode() & 0o022 != 0 {
        return Err(missing(
            "the root helper's socket directory is not root's alone",
        ));
    }
    let found =
        std::fs::symlink_metadata(socket).map_err(|_| missing("no root helper is running"))?;
    if !found.file_type().is_socket() || found.uid() != owner || found.mode() & 0o007 != 0 {
        return Err(missing("the root helper's socket is not root's"));
    }
    let mut stream = tokio::time::timeout(IO_TIMEOUT, UnixStream::connect(socket))
        .await
        .map_err(|_| refused("ipc_timeout", "timed out connecting to the root helper"))?
        .map_err(|_| missing("no root helper answers"))?;
    if stream.peer_cred().map_err(io_error)?.uid() != owner {
        return Err(missing(
            "the process on the root helper's socket is not root",
        ));
    }
    let held = match request {
        RootHelperRequest::Run { wait_ms, .. } => Duration::from_millis(*wait_ms),
        RootHelperRequest::Facts {} => Duration::ZERO,
    };
    let bytes = serde_json::to_vec(request).map_err(|e| refused("serialize", e.to_string()))?;
    write_frame(&mut stream, &bytes, MAX_FRAME_BYTES).await?;
    let bytes = read_frame_within(&mut stream, MAX_RESPONSE_BYTES, IO_TIMEOUT + held).await?;
    serde_json::from_slice(&bytes).map_err(|e| refused("invalid_response", e.to_string()))
}

#[cfg(test)]
mod tests;
