//! Private per-user local IPC. This authorizes an OS user, not individual applications.
//! Framing and the request exchange are shared; endpoint creation, privacy, and
//! peer identity are native (`unix`, `windows`).

use devagotchi_contracts::*;
use std::time::Duration;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// The root helper's socket: root serving the broker's account (root steps, C6).
#[cfg(unix)]
mod helper;
#[cfg(unix)]
pub use helper::*;
#[cfg(unix)]
mod unix;
#[cfg(unix)]
pub use unix::*;
#[cfg(windows)]
mod windows;
/// Win32 identity and private-state checks shared by IPC and the journal.
#[cfg(windows)]
pub use windows::security;
#[cfg(windows)]
pub use windows::*;

pub const MAX_RESPONSE_BYTES: usize = 256 * 1024;

/// The largest request frame and answer frame for a request: the ordinary ones, or a chunk's
/// frame on the side that carries a file chunk (`MAX_CHUNK_FRAME_BYTES`, the contracts'
/// `transfer`). The broker holds a request to the same limit after it reads it.
pub fn frame_limits(sends_chunk: bool, answers_chunk: bool) -> (usize, usize) {
    (
        if sends_chunk {
            MAX_CHUNK_FRAME_BYTES
        } else {
            MAX_FRAME_BYTES
        },
        if answers_chunk {
            MAX_CHUNK_FRAME_BYTES
        } else {
            MAX_RESPONSE_BYTES
        },
    )
}
/// How long a client waits for each frame, and for the broker's answer beyond the request's
/// own `held_for`: a broker that may queue a request bounds that queue below it.
pub const IO_TIMEOUT: Duration = Duration::from_secs(5);

pub async fn read_frame<R: AsyncRead + Unpin>(
    reader: &mut R,
    limit: usize,
) -> BridgeResult<Vec<u8>> {
    read_frame_within(reader, limit, IO_TIMEOUT).await
}

/// Read one frame, allowing `within` for it to arrive: a request the broker holds (a wait)
/// is answered only when something changes or its own timeout passes.
pub async fn read_frame_within<R: AsyncRead + Unpin>(
    reader: &mut R,
    limit: usize,
    within: Duration,
) -> BridgeResult<Vec<u8>> {
    let operation = async {
        let length = reader.read_u32().await.map_err(io_error)? as usize;
        if length == 0 || length > limit {
            return Err(BridgeError::new(
                "frame_size",
                format!("Frame must contain 1..={limit} bytes"),
            ));
        }
        let mut bytes = vec![0; length];
        reader.read_exact(&mut bytes).await.map_err(io_error)?;
        Ok(bytes)
    };
    tokio::time::timeout(within, operation)
        .await
        .map_err(|_| BridgeError::new("ipc_timeout", "Timed out reading a local IPC frame"))?
}

pub async fn write_frame<W: AsyncWrite + Unpin>(
    writer: &mut W,
    bytes: &[u8],
    limit: usize,
) -> BridgeResult<()> {
    if bytes.is_empty() || bytes.len() > limit {
        return Err(BridgeError::new(
            "frame_size",
            "Serialized response exceeds the wire limit",
        ));
    }
    tokio::time::timeout(IO_TIMEOUT, async {
        writer
            .write_u32(bytes.len() as u32)
            .await
            .map_err(io_error)?;
        writer.write_all(bytes).await.map_err(io_error)?;
        writer.flush().await.map_err(io_error)
    })
    .await
    .map_err(|_| BridgeError::new("ipc_timeout", "Timed out writing a local IPC frame"))?
}

pub fn io_error(error: std::io::Error) -> BridgeError {
    BridgeError::new("ipc_io", error.to_string())
}

/// One request to the broker over a connection `connect` opens, carrying the call this task
/// serves when it serves one (`devagotchi_diagnostics::trace`): then the round trip is
/// recorded as the call's `ipc` hop and the broker's own hops beside it. A broker too old to
/// read a trace refuses it before running anything, and is asked again without one.
async fn request_on<S, F, C>(connect: C, body: RequestBody) -> BridgeResult<ResponseBody>
where
    S: AsyncRead + AsyncWrite + Unpin,
    F: std::future::Future<Output = BridgeResult<S>>,
    C: Fn() -> F,
{
    let Some(trace) = devagotchi_diagnostics::trace::context() else {
        return exchange(&mut connect().await?, body, None).await.0;
    };
    let started = std::time::Instant::now();
    let (answer, hops) = exchange(&mut connect().await?, body.clone(), Some(trace)).await;
    let (answer, hops) = match answer {
        Err(error) if error.code == "invalid_request" && error.message.contains("trace") => {
            exchange(&mut connect().await?, body, None).await
        }
        answer => (answer, hops),
    };
    devagotchi_diagnostics::trace::record(Hop::since(HOP_IPC, started));
    devagotchi_diagnostics::trace::extend(hops);
    answer
}

/// The broker's answer to a request that carried a trace, or to one that did not.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum Answer {
    Traced(TracedWireResponse),
    Plain(WireResponse),
}

/// One framed request and response on an already authenticated connection, and the hops the
/// broker timed when the request carried `trace`.
async fn exchange<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    body: RequestBody,
    trace: Option<TraceContext>,
) -> (BridgeResult<ResponseBody>, Vec<Hop>) {
    let within = IO_TIMEOUT + body.held_for();
    let (sends, answers) = frame_limits(body.sends_chunk(), body.answers_chunk());
    let sent = async {
        let bytes = serde_json::to_vec(&WireRequest {
            api_version: API_VERSION,
            request: body,
            trace,
        })
        .map_err(|e| BridgeError::new("serialize", e.to_string()))?;
        write_frame(stream, &bytes, sends).await?;
        let bytes = read_frame_within(stream, answers, within).await?;
        serde_json::from_slice::<Answer>(&bytes)
            .map_err(|e| BridgeError::new("invalid_response", e.to_string()))
    };
    let (response, hops) = match sent.await {
        Ok(Answer::Traced(traced)) => (traced.traced, traced.hops),
        Ok(Answer::Plain(response)) => (response, Vec::new()),
        Err(error) => return (Err(error), Vec::new()),
    };
    match response {
        WireResponse::Ok(body) => (Ok(body), hops),
        WireResponse::Error(error) => (Err(error), hops),
    }
}

/// Granted envelopes retain their authority across the private local connection.
async fn remote_exchange<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    wire: RemoteWireRequest,
) -> BridgeResult<RemoteReply> {
    let held = wire.remote.held_for();
    let (sends, answers) = frame_limits(wire.remote.sends_chunk(), wire.remote.answers_chunk());
    let bytes =
        serde_json::to_vec(&wire).map_err(|e| BridgeError::new("serialize", e.to_string()))?;
    write_frame(stream, &bytes, sends).await?;
    let bytes = read_frame_within(stream, answers, IO_TIMEOUT + held).await?;
    match serde_json::from_slice(&bytes)
        .map_err(|e| BridgeError::new("invalid_response", e.to_string()))?
    {
        RemoteWireResponse::Ok(reply) => Ok(reply),
        RemoteWireResponse::Error(error) => Err(error),
    }
}

/// A private state directory for tests, created as the broker creates one.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub fn private_test_state(parent: &std::path::Path) -> std::path::PathBuf {
    #[cfg(unix)]
    {
        // tempfile creates its directories with mode 0700.
        parent.to_path_buf()
    }
    #[cfg(windows)]
    {
        let state = parent.join("state");
        let operator = security::Operator::current().unwrap();
        security::create_private_directory(&state, &operator.user).unwrap();
        state
    }
}
