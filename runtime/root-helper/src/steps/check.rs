//! Whether to believe a step: the hub's signature under the pinned key, over the statement's
//! exact bytes; then the statement's own rules; then that it names the pinned hub and this
//! machine. Whether it may still start, and whether it ran before, are `super`'s to decide.

use base64::{Engine as _, engine::general_purpose::STANDARD as BASE64};
use devagotchi_contracts::{
    BridgeError, BridgeResult, RootStep, SignedRootStep, root_step_signing_message,
};
use ed25519_dalek::{Signature, VerifyingKey};

/// The step `signed` holds, when the hub that this helper pinned signed it for this machine.
pub fn verify(
    signed: &SignedRootStep,
    key: &VerifyingKey,
    hub: &str,
    machine: &str,
) -> BridgeResult<RootStep> {
    let unsigned = || {
        BridgeError::new(
            "invalid_signature",
            "this step does not carry the pinned hub's signature",
        )
    };
    let signature: [u8; 64] = BASE64
        .decode(&signed.signature)
        .ok()
        .and_then(|bytes| bytes.try_into().ok())
        .ok_or_else(unsigned)?;
    key.verify_strict(
        &root_step_signing_message(&signed.statement),
        &Signature::from_bytes(&signature),
    )
    .map_err(|_| unsigned())?;
    let step: RootStep = serde_json::from_str(&signed.statement)
        .map_err(|e| BridgeError::new("invalid_root_step", e.to_string()))?;
    step.check()?;
    if step.hub != hub {
        return Err(BridgeError::new(
            "wrong_hub",
            "this step was signed for another hub than the one this helper pinned",
        ));
    }
    if step.machine != machine {
        return Err(BridgeError::new(
            "wrong_machine",
            format!("this step is for {}, not this machine", step.machine),
        ));
    }
    Ok(step)
}
