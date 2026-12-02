//! What the document tests share: a broker whose render child is this binary
//! (`devagotchi render`) with the font pack committed in the repository, and a PNG to show.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use devagotchi_machine_engine::broker::{Broker, BrokerConfig, ExecPolicy};

/// A granted broker over `workspace` whose document jobs run this binary's `render`.
pub fn broker(workspace: &Path) -> Arc<Broker> {
    let mut config: BrokerConfig = serde_json::from_value(serde_json::json!({
        "workspace": workspace.display().to_string(),
        "exec_policy": "granted",
    }))
    .unwrap();
    assert_eq!(config.exec_policy, ExecPolicy::Granted);
    let pack = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../engine/documents/fonts");
    config.documents.fonts_dirs = vec![dunce::canonicalize(pack).unwrap().display().to_string()];
    let broker = Broker::open(config, &devagotchi_ipc::private_test_state(workspace)).unwrap();
    broker.render_with(
        PathBuf::from(env!("CARGO_BIN_EXE_devagotchi")),
        vec![OsString::from("render")],
        Vec::new(),
    );
    broker
}

/// A one-pixel PNG, made by hand: signature, IHDR, IDAT (a stored zlib block) and IEND.
pub fn png() -> Vec<u8> {
    fn chunk(out: &mut Vec<u8>, kind: &[u8], data: &[u8]) {
        out.extend((data.len() as u32).to_be_bytes());
        let mut body = kind.to_vec();
        body.extend(data);
        let mut crc = 0xFFFF_FFFFu32;
        for byte in &body {
            crc ^= u32::from(*byte);
            for _ in 0..8 {
                crc = if crc & 1 == 1 {
                    (crc >> 1) ^ 0xEDB8_8320
                } else {
                    crc >> 1
                };
            }
        }
        out.extend(&body);
        out.extend((!crc).to_be_bytes());
    }
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    chunk(&mut out, b"IHDR", &[0, 0, 0, 1, 0, 0, 0, 1, 8, 2, 0, 0, 0]);
    let raw = [0u8, 0, 128, 255];
    let (mut a, mut b) = (1u32, 0u32);
    for byte in raw {
        a = (a + u32::from(byte)) % 65521;
        b = (b + a) % 65521;
    }
    let mut zlib = vec![0x78, 0x01, 0x01, 4, 0, 0xFB, 0xFF];
    zlib.extend(raw);
    zlib.extend(((b << 16) | a).to_be_bytes());
    chunk(&mut out, b"IDAT", &zlib);
    chunk(&mut out, b"IEND", &[]);
    out
}
