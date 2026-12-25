//! `operation_get` and `operation_list`: an operation's kept state, or a page of the caller's
//! operations, newest first, each with whether it waits at a prompt now (`prompt`).

use super::*;

/// Longest command line a list shows; the rest is cut.
const DISPLAY_CHARS: usize = 512;

impl Broker {
    pub(super) fn get(&self, id: &str, caller: Option<&Caller>) -> BridgeResult<OperationView> {
        let id = validate_id(id)?;
        let state = self.shared.lock();
        Ok(reach(&state.operations, &id, caller)?.shown())
    }

    pub(super) fn list(&self, input: ListInput) -> BridgeResult<OperationsPage> {
        if !(1..=MAX_LIST_LIMIT).contains(&input.limit) {
            return Err(invalid(format!("limit must be 1..={MAX_LIST_LIMIT}")));
        }
        let scope = input.scope.unwrap_or_default();
        let state = self.shared.lock();
        let mut operations: Vec<&Operation> = state
            .operations
            .values()
            .filter(|operation| {
                visible(
                    operation.record.owner.as_ref(),
                    input.caller.as_ref(),
                    scope,
                )
            })
            .collect();
        operations.sort_by(|left, right| {
            let (left, right) = (&left.record.view, &right.record.view);
            right
                .created_at_ms
                .cmp(&left.created_at_ms)
                .then_with(|| right.operation_id.cmp(&left.operation_id))
        });
        let offset = usize::try_from(input.offset)
            .unwrap_or(usize::MAX)
            .min(operations.len());
        let end = offset
            .saturating_add(input.limit as usize)
            .min(operations.len());
        let now = Instant::now();
        let summaries = operations[offset..end]
            .iter()
            .map(|operation| {
                let view = &operation.record.view;
                OperationSummary {
                    operation_id: view.operation_id.clone(),
                    state: view.state.clone(),
                    created_at_ms: view.created_at_ms,
                    updated_at_ms: view.updated_at_ms,
                    display_command: display(view),
                    interactive: view
                        .interactive
                        .as_ref()
                        .map(|interactive| interactive.mode),
                    awaiting_input: match operation.at_prompt(now) {
                        prompt::AtPrompt::Yes(prompt) => Some(prompt),
                        prompt::AtPrompt::No | prompt::AtPrompt::Soon(_) => None,
                    },
                }
            })
            .collect();
        Ok(OperationsPage {
            operations: summaries,
            next_offset: (end < operations.len()).then_some(end as u64),
        })
    }
}

/// The command a list shows: JSON quoting makes control characters and argument boundaries
/// visible; this preview is plain text and is never parsed back into a command.
fn display(view: &OperationView) -> String {
    let mut display = std::iter::once(&view.executable)
        .chain(view.args.iter())
        .map(|part| serde_json::to_string(part).expect("Strings are serializable"))
        .collect::<Vec<_>>()
        .join(" ");
    if display.len() > DISPLAY_CHARS {
        let mut boundary = DISPLAY_CHARS - 3;
        while !display.is_char_boundary(boundary) {
            boundary -= 1;
        }
        display.truncate(boundary);
        display.push('…');
    }
    display
}
