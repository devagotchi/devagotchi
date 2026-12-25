//! `operation_wait` and the desktop's `operations_changed`: answers held until something
//! changes, sleeping on the broker's change signals instead of asking again and again. At most
//! `MAX_WAITERS` are held at once, so ordinary requests always get a connection.

use super::*;

impl Broker {
    /// Answer when the operation settles (or, with `output_after`, when output past that
    /// sequence exists; or, for an interactive one, when it waits at a prompt), or at
    /// `timeout_ms` unchanged. It sleeps on the broker's change signal: nothing is re-read
    /// until something changed, or until a prompt's quiet moment has passed.
    pub(super) async fn wait(&self, input: WaitInput) -> BridgeResult<OperationView> {
        let id = validate_id(&input.operation_id)?;
        if !(1..=MAX_WAIT_MS).contains(&input.timeout_ms) {
            return Err(invalid(format!("timeout_ms must be 1..={MAX_WAIT_MS}")));
        }
        let Ok(_waiting) = self.shared.waiters.try_acquire() else {
            return Err(BridgeError::new(
                "wait_busy",
                format!(
                    "this broker is already holding {MAX_WAITERS} waits; use operation_get, or wait again shortly"
                ),
            ));
        };
        let mut changes = self.shared.changes.subscribe();
        let until = Instant::now() + Duration::from_millis(input.timeout_ms);
        loop {
            changes.borrow_and_update();
            let mut wake = until;
            {
                let state = self.shared.lock();
                let operation = reach(&state.operations, &id, input.caller.as_ref())?;
                let record = &operation.record;
                let settled = record.view.state.terminal() && !operation.active;
                let output = input
                    .output_after
                    .is_some_and(|after| record.latest_sequence > after);
                match operation.at_prompt(Instant::now()) {
                    prompt::AtPrompt::Yes(_) => return Ok(operation.shown()),
                    prompt::AtPrompt::Soon(at) => wake = wake.min(at),
                    prompt::AtPrompt::No => {}
                }
                if settled || output {
                    return Ok(operation.shown());
                }
            }
            match tokio::time::timeout_at(wake, changes.changed()).await {
                Ok(Ok(())) => {}
                // A prompt's quiet moment passed: look again.
                Err(_) if wake < until => {}
                // The deadline, or a broker going away: answer with what is there now.
                _ => return self.get(&id, input.caller.as_ref()),
            }
        }
    }

    /// Answer when the operations revision differs from `after_revision`, or at
    /// `timeout_ms` with it unchanged.
    pub(super) async fn operations_changed(&self, input: ChangesInput) -> BridgeResult<Revision> {
        if !(1..=MAX_WAIT_MS).contains(&input.timeout_ms) {
            return Err(invalid(format!("timeout_ms must be 1..={MAX_WAIT_MS}")));
        }
        let mut roster = self.shared.roster.subscribe();
        let current = *roster.borrow_and_update();
        if input.after_revision != Some(current) {
            return Ok(Revision { revision: current });
        }
        let Ok(_waiting) = self.shared.waiters.try_acquire() else {
            return Err(BridgeError::new(
                "wait_busy",
                format!("this broker is already holding {MAX_WAITERS} waits; wait again shortly"),
            ));
        };
        let _ = timeout(Duration::from_millis(input.timeout_ms), roster.changed()).await;
        Ok(Revision {
            revision: *roster.borrow(),
        })
    }
}
