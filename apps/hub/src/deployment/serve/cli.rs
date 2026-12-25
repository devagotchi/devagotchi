//! `devagotchi hub ready --config ABS_JSON`: whether the hub on this host takes requests, as
//! its `/readyz` says ([`super::service`]), asked on the address its config listens on (on
//! loopback when it listens on every address). Exit 0 when it answers 200, 1 otherwise: a
//! container's healthcheck, in an image that carries no curl.

use std::{
    ffi::OsString,
    io::{Read, Write},
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream},
    path::{Path, PathBuf},
    time::Duration,
};

use devagotchi_contracts::{BridgeError, BridgeResult};

use super::service::READY_PATH;
use crate::engine::cli::Command;

/// How long the question may take, connecting, asking and reading the answer, each.
const ASK: Duration = Duration::from_secs(3);

pub(crate) fn parse(args: Vec<OsString>) -> BridgeResult<Command> {
    match args.as_slice() {
        [flag, config] if flag == "--config" && Path::new(config).is_absolute() => {
            Ok(Command::Ready(PathBuf::from(config)))
        }
        _ => Err(BridgeError::new(
            "invalid_cli",
            "ready needs --config ABS_JSON",
        )),
    }
}

/// Asked every few seconds, it reads only the config's `listen`: the rest is `serve`'s to check.
pub(crate) fn ready(config: &Path) -> BridgeResult<()> {
    #[derive(serde::Deserialize)]
    struct Listening {
        listen: String,
    }
    let invalid =
        |why: String| BridgeError::new("invalid_config", format!("{}: {why}", config.display()));
    let text = std::fs::read_to_string(config).map_err(|error| invalid(error.to_string()))?;
    let listening: Listening =
        serde_json::from_str(&text).map_err(|error| invalid(error.to_string()))?;
    let listen: SocketAddr = listening
        .listen
        .parse()
        .map_err(|_| invalid("listen is not an address and port".into()))?;
    let at = SocketAddr::new(loopback_for(listen.ip()), listen.port());
    let not_ready = |why: String| BridgeError::new("not_ready", format!("{at}{READY_PATH}: {why}"));
    let mut stream =
        TcpStream::connect_timeout(&at, ASK).map_err(|error| not_ready(error.to_string()))?;
    stream
        .set_read_timeout(Some(ASK))
        .and_then(|()| stream.set_write_timeout(Some(ASK)))
        .map_err(|error| not_ready(error.to_string()))?;
    write!(
        stream,
        "GET {READY_PATH} HTTP/1.1\r\nHost: {at}\r\nConnection: close\r\n\r\n"
    )
    .map_err(|error| not_ready(error.to_string()))?;
    let mut answer = Vec::new();
    stream
        .take(4096)
        .read_to_end(&mut answer)
        .map_err(|error| not_ready(error.to_string()))?;
    let status = String::from_utf8_lossy(&answer)
        .split_whitespace()
        .nth(1)
        .unwrap_or("no answer")
        .to_string();
    if status == "200" {
        Ok(())
    } else {
        Err(not_ready(format!("answered {status}")))
    }
}

/// Where to ask a hub that listens on `ip`: on loopback when it listens on every address.
fn loopback_for(ip: IpAddr) -> IpAddr {
    match ip {
        IpAddr::V4(ip) if ip.is_unspecified() => Ipv4Addr::LOCALHOST.into(),
        IpAddr::V6(ip) if ip.is_unspecified() => Ipv6Addr::LOCALHOST.into(),
        ip => ip,
    }
}
