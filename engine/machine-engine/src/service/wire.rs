//! Authenticate the local OS peer before choosing the local or granted envelope.
use crate::broker::Broker;
use devagotchi_contracts::*;
use devagotchi_ipc as ipc;
use serde::Deserialize;

#[derive(Deserialize)]
#[serde(untagged)]
enum Request {
    Local(WireRequest),
    Remote(RemoteWireRequest),
}

pub(super) async fn exchange(broker: &Broker, stream: &mut ipc::Connection) -> BridgeResult<()> {
    let mut answers = ipc::MAX_RESPONSE_BYTES;
    let result = async {
        ipc::verify_peer(stream)?;
        // A chunk write is the one request past the ordinary frame: read up to a chunk's
        // frame, and `dispatch` holds every other request to the ordinary one.
        let bytes = ipc::read_frame(stream, MAX_CHUNK_FRAME_BYTES).await?;
        dispatch(broker, &bytes, &mut answers).await
    }
    .await;
    let bytes = match result {
        Ok(bytes) => bytes,
        // Both response families deliberately use the same closed error shape.
        Err(error) => serde_json::to_vec(&WireResponse::Error(error)).map_err(serialization)?,
    };
    ipc::write_frame(stream, &bytes, answers).await
}

/// Answer one request read from `bytes`; `answers` becomes the largest answer frame it may
/// take (a chunk read's is larger).
async fn dispatch(broker: &Broker, bytes: &[u8], answers: &mut usize) -> BridgeResult<Vec<u8>> {
    let request: Request = serde_json::from_slice(bytes)
        .map_err(|e| BridgeError::new("invalid_request", e.to_string()))?;
    let (sends, answer) = match &request {
        Request::Local(local) => {
            ipc::frame_limits(local.request.sends_chunk(), local.request.answers_chunk())
        }
        Request::Remote(remote) => {
            ipc::frame_limits(remote.remote.sends_chunk(), remote.remote.answers_chunk())
        }
    };
    if bytes.len() > sends {
        return Err(BridgeError::new(
            "frame_size",
            format!("Frame must contain 1..={sends} bytes"),
        ));
    }
    *answers = answer;
    match request {
        Request::Local(request) => {
            if request.api_version != API_VERSION {
                return Err(BridgeError::new(
                    "api_version",
                    "unsupported broker API version",
                ));
            }
            let method = request.request.method();
            let Some(context) = devagotchi_diagnostics::trace::accepted(request.trace) else {
                let response = settled(method, broker.handle(request.request)).await;
                return serde_json::to_vec(&response).map_err(serialization);
            };
            // A traced call (D1, D2): its id on every line it logs here and in the render
            // child, and the broker's hops back with the answer.
            let call = devagotchi_diagnostics::trace::Call::of(context);
            let traced = devagotchi_diagnostics::trace::scope(
                call.clone(),
                settled(method, broker.handle(request.request)),
            )
            .await;
            serde_json::to_vec(&TracedWireResponse {
                traced,
                hops: call.hops(),
            })
            .map_err(serialization)
        }
        Request::Remote(request) => {
            // A granted call (a hub user's), logged as a local one is: what it asked, how it
            // went and how long it took.
            let action = request.remote.action();
            let tool = request.remote.carried().unwrap_or("");
            let started = std::time::Instant::now();
            tracing::debug!(target: "broker", remote = action, tool, "request");
            let answer = broker.handle_remote(request).await;
            let outcome = match &answer {
                Ok(_) => "ok",
                Err(error) => error.code.as_str(),
            };
            tracing::info!(
                target: "broker",
                remote = action,
                tool,
                ms = started.elapsed().as_secs_f64() * 1000.0,
                outcome,
                "settled"
            );
            let response = match answer {
                Ok(body) => RemoteWireResponse::Ok(body),
                Err(error) => RemoteWireResponse::Error(error),
            };
            serde_json::to_vec(&response).map_err(serialization)
        }
    }
}
/// `handling` answered, with one log line saying how it went and how long it took, and the
/// broker's hop recorded into the call it serves.
async fn settled(
    method: &'static str,
    handling: impl std::future::Future<Output = BridgeResult<ResponseBody>>,
) -> WireResponse {
    let started = std::time::Instant::now();
    tracing::debug!(target: "broker", tool = method, "request");
    let answer = handling.await;
    let hop = Hop::since(HOP_BROKER, started);
    let outcome = match &answer {
        Ok(_) => "ok",
        Err(error) => error.code.as_str(),
    };
    tracing::info!(
        target: "broker",
        tool = method,
        ms = hop.micros as f64 / 1000.0,
        outcome,
        "settled"
    );
    devagotchi_diagnostics::trace::record(hop);
    match answer {
        Ok(body) => WireResponse::Ok(body),
        Err(error) => WireResponse::Error(error),
    }
}

fn serialization(error: serde_json::Error) -> BridgeError {
    BridgeError::new("serialize", error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::broker::{BrokerConfig, ExecPolicy};
    #[tokio::test]
    async fn remote_ipc_preserves_envelope_and_uses_private_native_peer_checks() {
        let dir = tempfile::tempdir().unwrap();
        // Let StateGuard create the leaf with native private permissions, as startup does.
        let state = dir.path().canonicalize().unwrap().join("state");
        let mut guard = ipc::StateGuard::acquire(&state).unwrap();
        let mut listener = guard.bind().await.unwrap();
        let broker = Broker::open(
            BrokerConfig {
                workspace: dir.path().display().to_string(),
                allowed_executables: vec![],
                output_limit_bytes: 8192,
                max_operations: 8,
                max_concurrent: 1,
                documents: Default::default(),
                default_shell: None,
                exec_policy: ExecPolicy::Granted,
                root_helper: None,
            },
            &state,
        )
        .unwrap();
        let serving = broker.clone();
        let server = tokio::spawn(async move {
            for _ in 0..3 {
                let mut connection = listener.accept().await.unwrap();
                exchange(&serving, &mut connection).await.unwrap();
            }
        });
        let reply = ipc::remote_request(
            guard.endpoint(),
            RemoteWireRequest {
                api_version: API_VERSION,
                remote: RemoteRequest::Capabilities {},
            },
        )
        .await
        .unwrap();
        assert!(
            matches!(reply,RemoteReply::Capabilities {version:REMOTE_ACCESS_VERSION,sandbox_levels,..} if sandbox_levels==vec![GrantLevel::Unsandboxed])
        );
        assert_eq!(
            ipc::remote_request(
                guard.endpoint(),
                RemoteWireRequest {
                    api_version: 99,
                    remote: RemoteRequest::Capabilities {}
                }
            )
            .await
            .unwrap_err()
            .code,
            "api_version"
        );
        let notice = GrantInterruption {
            origin: GrantOrigin {
                hub: "a".repeat(64),
                machine: "machine".into(),
                generation: "generation".into(),
            },
            grant_id: "grant".into(),
            minimum_version: 2,
        };
        assert!(matches!(
            ipc::remote_request(
                guard.endpoint(),
                RemoteWireRequest {
                    api_version: API_VERSION,
                    remote: RemoteRequest::Interrupt { notice }
                }
            )
            .await
            .unwrap(),
            RemoteReply::Interrupted { count: 0 }
        ));
        server.await.unwrap();
        broker.shutdown().await;
    }

    /// One call followed into the broker (D1, D2): the request carries its id, the broker's
    /// log line names it, and the answer brings the broker's hop back beside the client's.
    #[tokio::test]
    async fn a_traced_request_is_logged_under_its_id_and_answered_with_its_hops() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().canonicalize().unwrap().join("state");
        let mut guard = ipc::StateGuard::acquire(&state).unwrap();
        let mut listener = guard.bind().await.unwrap();
        let broker = Broker::open(
            BrokerConfig {
                workspace: dir.path().display().to_string(),
                allowed_executables: vec![],
                output_limit_bytes: 8192,
                max_operations: 8,
                max_concurrent: 1,
                documents: Default::default(),
                default_shell: None,
                exec_policy: ExecPolicy::Granted,
                root_helper: None,
            },
            &state,
        )
        .unwrap();
        let (_logging, log) = devagotchi_diagnostics::logs::capture("broker", "info");
        let serving = broker.clone();
        let server = tokio::spawn(async move {
            for _ in 0..2 {
                let mut connection = listener.accept().await.unwrap();
                exchange(&serving, &mut connection).await.unwrap();
            }
        });
        let capabilities = || RequestBody::BrokerCapabilities(CapabilitiesInput {});
        let call = devagotchi_diagnostics::trace::Call::new(false);
        let answer = devagotchi_diagnostics::trace::scope(
            call.clone(),
            ipc::request(guard.endpoint(), capabilities()),
        )
        .await
        .unwrap();
        assert!(matches!(answer, ResponseBody::Capabilities(_)));
        let hops: Vec<String> = call.hops().into_iter().map(|hop| hop.name).collect();
        assert_eq!(
            hops,
            [HOP_IPC, HOP_BROKER],
            "the client's hop, then the broker's"
        );
        // Without a call to serve, the request carries no trace and the answer is the old one.
        ipc::request(guard.endpoint(), capabilities())
            .await
            .unwrap();
        server.await.unwrap();
        let lines = log.lines();
        let settled: Vec<&serde_json::Value> = lines
            .iter()
            .filter(|line| line["message"] == "settled")
            .collect();
        assert_eq!(settled.len(), 2, "{lines:?}");
        assert_eq!(settled[0]["request_id"], call.request_id());
        assert_eq!(settled[0]["tool"], "broker_capabilities");
        assert_eq!(settled[0]["outcome"], "ok");
        assert!(settled[1].get("request_id").is_none(), "{:?}", settled[1]);
        broker.shutdown().await;
    }

    /// A granted call (a hub user's, through the link) is logged as a local one is: what it
    /// asked, how it went and how long it took.
    #[tokio::test]
    async fn a_granted_request_is_logged_with_its_action_and_time() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().canonicalize().unwrap().join("state");
        let mut guard = ipc::StateGuard::acquire(&state).unwrap();
        let mut listener = guard.bind().await.unwrap();
        let broker = Broker::open(
            BrokerConfig {
                workspace: dir.path().display().to_string(),
                allowed_executables: vec![],
                output_limit_bytes: 8192,
                max_operations: 8,
                max_concurrent: 1,
                documents: Default::default(),
                default_shell: None,
                exec_policy: ExecPolicy::Granted,
                root_helper: None,
            },
            &state,
        )
        .unwrap();
        let (_logging, log) = devagotchi_diagnostics::logs::capture("broker", "info");
        let serving = broker.clone();
        let server = tokio::spawn(async move {
            let mut connection = listener.accept().await.unwrap();
            exchange(&serving, &mut connection).await.unwrap();
        });
        let wire = RemoteWireRequest {
            api_version: API_VERSION,
            remote: RemoteRequest::Capabilities {},
        };
        ipc::remote_request(guard.endpoint(), wire).await.unwrap();
        server.await.unwrap();
        let lines = log.lines();
        let settled: Vec<&serde_json::Value> = lines
            .iter()
            .filter(|line| line["message"] == "settled")
            .collect();
        assert_eq!(settled.len(), 1, "{lines:?}");
        assert_eq!(settled[0]["remote"], "capabilities");
        assert_eq!(settled[0]["outcome"], "ok");
        assert!(settled[0]["ms"].is_number(), "{:?}", settled[0]);
        broker.shutdown().await;
    }

    #[test]
    fn remote_ipc_cannot_fall_back_to_a_local_request() {
        let bytes=br#"{"api_version":1,"remote":{"action":"capabilities"},"request":{"method":"operation_get","params":{"operation_id":"id"}}}"#;
        assert!(serde_json::from_slice::<Request>(bytes).is_err());
        assert!(
            serde_json::from_slice::<Request>(
                br#"{"api_version":1,"remote":{"action":"capabilities","grant_id":"operator"}}"#
            )
            .is_err()
        );
    }

    fn files_broker(dir: &std::path::Path, state: &std::path::Path) -> std::sync::Arc<Broker> {
        Broker::open(
            BrokerConfig {
                workspace: dir.display().to_string(),
                allowed_executables: vec![],
                output_limit_bytes: 8192,
                max_operations: 8,
                max_concurrent: 1,
                documents: Default::default(),
                default_shell: None,
                exec_policy: ExecPolicy::Granted,
                root_helper: None,
            },
            state,
        )
        .unwrap()
    }

    /// A whole chunk crosses the local IPC both ways (C7's copy failed here: a chunk was past
    /// the ordinary frames, and the broker hung up).
    #[tokio::test]
    async fn a_whole_chunk_is_written_and_read_back_over_the_local_ipc() {
        use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
        use sha2::{Digest, Sha256};
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().canonicalize().unwrap().join("state");
        let mut guard = ipc::StateGuard::acquire(&state).unwrap();
        let mut listener = guard.bind().await.unwrap();
        let broker = files_broker(&dir.path().canonicalize().unwrap(), &state);
        let serving = broker.clone();
        let server = tokio::spawn(async move {
            for _ in 0..2 {
                let mut connection = listener.accept().await.unwrap();
                exchange(&serving, &mut connection).await.unwrap();
            }
        });
        let bytes: Vec<u8> = (0..MAX_CHUNK_BYTES).map(|i| (i % 251) as u8).collect();
        let written = ipc::request(
            guard.endpoint(),
            RequestBody::FileChunkWrite(ChunkWriteInput {
                path: "big.bin".into(),
                transfer: "copy-0123456789".into(),
                offset: 0,
                bytes_base64: BASE64.encode(&bytes),
                expected_sha256: None,
                create_dirs: false,
                sha256: Some(hex::encode(Sha256::digest(&bytes))),
            }),
        )
        .await
        .unwrap();
        let ResponseBody::ChunkWritten(written) = written else {
            panic!("{written:?}");
        };
        assert_eq!(written.done.unwrap().size, MAX_CHUNK_BYTES as u64);
        let read = ipc::request(
            guard.endpoint(),
            RequestBody::FileChunkRead(ChunkReadInput {
                path: "big.bin".into(),
                offset: 0,
                max_bytes: MAX_CHUNK_BYTES,
                identity: None,
            }),
        )
        .await
        .unwrap();
        let ResponseBody::Chunk(chunk) = read else {
            panic!("{read:?}");
        };
        assert!(chunk.eof);
        assert_eq!(BASE64.decode(chunk.bytes_base64).unwrap(), bytes);
        server.await.unwrap();
        broker.shutdown().await;
    }

    /// Only a chunk write takes the larger frame: any other request past the ordinary one is
    /// refused once read, before it is handled.
    #[tokio::test]
    async fn any_other_request_past_the_ordinary_frame_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().canonicalize().unwrap().join("state");
        let _guard = ipc::StateGuard::acquire(&state).unwrap();
        let broker = files_broker(&dir.path().canonicalize().unwrap(), &state);
        let bytes = serde_json::to_vec(&WireRequest {
            api_version: API_VERSION,
            request: RequestBody::FileWrite(
                serde_json::from_value(
                    serde_json::json!({"path": "a.txt", "text": "a".repeat(MAX_FRAME_BYTES)}),
                )
                .unwrap(),
            ),
            trace: None,
        })
        .unwrap();
        let mut answers = 0;
        let refused = dispatch(&broker, &bytes, &mut answers).await.unwrap_err();
        assert_eq!(refused.code, "frame_size");
        assert!(!dir.path().join("a.txt").exists());
        broker.shutdown().await;
    }
}
