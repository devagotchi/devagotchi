//! One call, as part of the request id it carries (D2): the id goes on to the broker and on
//! this link's log line, and the hops the machine timed go back with the answer. The frame
//! dispatch stays in `session/mod.rs`; this file only times and logs the answer it gets.

use devagotchi_contracts::{HOP_MACHINE, Hop, WireRequest, WireResponse};
use devagotchi_diagnostics::trace;

use super::handle;

/// [`handle`], as part of the call the request carries when it carries one: the hops the
/// machine timed (`machine`, then the broker's `ipc`, `broker`, `render`) go back with the
/// answer. An untraced request is answered as before, with no hops.
pub(super) async fn traced(
    broker: &std::path::Path,
    mut request: WireRequest,
) -> (WireResponse, Option<Vec<Hop>>) {
    let method = request.request.method();
    let Some(context) = trace::accepted(request.trace.take()) else {
        return (handle(broker, request).await, None);
    };
    let call = trace::Call::of(context);
    let started = std::time::Instant::now();
    let response = trace::scope(call.clone(), async {
        tracing::debug!(target: "link", tool = method, "call");
        let response = handle(broker, request).await;
        let outcome = match &response {
            WireResponse::Ok(_) => "ok",
            WireResponse::Error(error) => error.code.as_str(),
        };
        tracing::info!(
            target: "link",
            tool = method,
            ms = started.elapsed().as_secs_f64() * 1000.0,
            outcome,
            "call"
        );
        response
    })
    .await;
    let mut hops = vec![Hop::since(HOP_MACHINE, started)];
    hops.extend(call.hops());
    (response, Some(hops))
}
