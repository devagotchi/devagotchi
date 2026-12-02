//! A persistence fault: the journal could not record what the broker did (or its registry was
//! poisoned), so admission closes and every active operation is marked unknown and asked to
//! stop. Its effects can no longer be certified; nothing new starts until the broker is
//! restarted (`recover.rs` reads the journal back then).

use super::*;

impl State {
    pub(super) fn fault(&mut self, error: BridgeError) {
        if self.persistence_fault.is_none() {
            eprintln!("Broker admission blocked: {error}");
            self.persistence_fault = Some(error.clone());
        }
        for operation in self
            .operations
            .values_mut()
            .filter(|operation| operation.active)
        {
            operation.persistence_fault = Some(error.to_string());
            operation.record.view.state = OperationState::Unknown;
            operation.record.view.updated_at_ms = now_ms();
            operation.record.view.output_complete = false;
            operation.record.view.cancellation_requested = true;
            operation.record.view.detail = Some(format!(
                "Critical persistence failure: {error}. Further starts are blocked; cancellation has been requested. Durable effects and execution status cannot be certified."
            ));
            if let Some(control) = &operation.control {
                let _ = control.send(Some(StopReason::PersistenceFailure));
            }
        }
    }
}
