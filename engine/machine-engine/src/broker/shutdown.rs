//! The broker's shutdown: stop searches, ask every running job to stop, wait a bounded time for
//! them to settle, and mark what did not as unknown rather than finished.

use super::*;

impl Broker {
    pub async fn shutdown(&self) {
        self.shared.searches.stop_all();
        {
            let mut state = self.shared.lock();
            state.closing = true;
            let ids: Vec<_> = state
                .operations
                .iter()
                .filter(|(_, operation)| operation.active)
                .map(|(id, _)| id.clone())
                .collect();
            for id in ids {
                let operation = state
                    .operations
                    .get_mut(&id)
                    .expect("ID came from this locked registry");
                operation.record.view.cancellation_requested = true;
                operation.record.view.updated_at_ms = now_ms();
                let view = operation.record.view.clone();
                let control = operation.control.clone();
                if let Err(error) = state.journal.update(&view) {
                    state.fault(error);
                }
                if let Some(control) = control {
                    let _ = control.send(Some(StopReason::Shutdown));
                }
            }
        }
        self.shared.changed();
        let settled = async {
            loop {
                let notified = self.shared.settlement.notified();
                if self.shared.lock().active_count == 0 {
                    return;
                }
                notified.await;
            }
        };
        if timeout(Duration::from_secs(8), settled).await.is_err() {
            let mut state = self.shared.lock();
            let ids: Vec<_> = state
                .operations
                .iter()
                .filter(|(_, operation)| operation.active)
                .map(|(id, _)| id.clone())
                .collect();
            for id in ids {
                let operation = state
                    .operations
                    .get_mut(&id)
                    .expect("ID came from this locked registry");
                operation.record.view.state = OperationState::Unknown;
                operation.record.view.output_complete = false;
                operation.record.view.updated_at_ms = now_ms();
                operation.record.view.detail = Some("Graceful shutdown settlement exceeded its bound; process effects and resource status remain unknown.".into());
                let view = operation.record.view.clone();
                if let Err(error) = state.journal.update(&view) {
                    state.fault(error);
                }
            }
            drop(state);
            self.shared.changed();
            eprintln!(
                "Broker shutdown: one or more owned jobs did not settle within eight seconds; state is unknown."
            );
        }
    }
}
