//! The helper's socket: each connection from the broker's account is one request, answered
//! from `crate::steps`. A connection from anyone else is closed unanswered and logged.
//!
//! # Owns
//!
//! The socket (`devagotchi_ipc::bind_helper`: root's, the broker's group, 0660).
//!
//! # Serves
//!
//! `facts` and `run` (`RootHelperRequest`), to the broker.
//!
//! # Settings
//!
//! The socket's path and the peer account, from `crate::config` (deploy-time).
//!
//! # Depends on
//!
//! `devagotchi_ipc`'s helper socket, `crate::steps`.

use std::path::Path;
use std::sync::Arc;

use devagotchi_contracts::*;
use devagotchi_ipc::{bind_helper, read_helper_request, write_helper_response};

use crate::config::HelperConfig;
use crate::steps::Steps;

/// Serve until the process is stopped.
pub async fn serve(config: &HelperConfig, steps: Arc<Steps>) -> BridgeResult<()> {
    let listener = bind_helper(Path::new(&config.socket), config.peer_uid, config.peer_gid).await?;
    eprintln!(
        "devagotchi-root-helper: serving uid {} on {}, for machine {} of {}",
        config.peer_uid, config.socket, config.machine, config.hub_url
    );
    loop {
        match listener.accept().await {
            Ok(mut stream) => {
                let steps = Arc::clone(&steps);
                tokio::spawn(async move {
                    let answer = match read_helper_request(&mut stream).await {
                        Ok(request) => answer(&steps, request).await,
                        Err(error) => RootHelperResponse::Error(error),
                    };
                    if let RootHelperResponse::Error(error) = &answer {
                        eprintln!(
                            "devagotchi-root-helper: refused: {}: {}",
                            error.code, error.message
                        );
                    }
                    if let Err(error) = write_helper_response(&mut stream, &answer).await {
                        eprintln!("devagotchi-root-helper: answering: {}", error.message);
                    }
                });
            }
            Err(error) => {
                eprintln!(
                    "devagotchi-root-helper: refused a connection: {}",
                    error.message
                );
            }
        }
    }
}

/// One request's answer.
pub async fn answer(steps: &Arc<Steps>, request: RootHelperRequest) -> RootHelperResponse {
    match request {
        RootHelperRequest::Facts {} => RootHelperResponse::Facts(steps.facts()),
        RootHelperRequest::Run { step, wait_ms } => match steps.run(&step, wait_ms).await {
            Ok(state) => RootHelperResponse::Step(state),
            Err(error) => RootHelperResponse::Error(error),
        },
    }
}
