//! The signals that are a level, read each time the meter collects: the MCP sessions open, the
//! machines linked, the build, the store's pool, and the process and its runtime.

use opentelemetry::KeyValue;
use opentelemetry::metrics::Meter;

use crate::ops::observe::model;

/// Report what is level now, each time the meter reads: the MCP sessions open by client family,
/// the machines linked, the build, the store's pool, and the process and its runtime. Called from
/// the hub's runtime once its parts exist.
pub fn watch(meter: &Meter, hub: &crate::clients::mcp::Hub, store: &devagotchi_store::Store) {
    devagotchi_store::metrics::observe_pool(meter, store);
    let sessions = hub.sessions.clone();
    let _ = meter
        .u64_observable_gauge(model::MCP_SESSIONS)
        .with_description("MCP sessions open now, by the family of AI client")
        .with_callback(move |observer| {
            for (client, open) in sessions.by_client() {
                observer.observe(open, &[KeyValue::new("client", client)]);
            }
        })
        .build();
    let links = hub.links.clone();
    let _ = meter
        .u64_observable_gauge(model::LINK_MACHINES)
        .with_description("Machines whose link is connected now")
        .with_callback(move |observer| {
            let linked = u64::try_from(links.linked()).unwrap_or(u64::MAX);
            observer.observe(linked, &[KeyValue::new("state", "connected")]);
        })
        .build();
    let edition = if hub.config.hosting().is_hosted() {
        "hosted"
    } else {
        "self_hosted"
    };
    let _ = meter
        .u64_observable_gauge(model::BUILD_INFO)
        .with_description("1, with the build this hub runs")
        .with_callback(move |observer| {
            observer.observe(
                1,
                &[
                    KeyValue::new("version", crate::ops::diagnostics::BUILD),
                    KeyValue::new("channel", crate::ops::diagnostics::channel()),
                    KeyValue::new("edition", edition),
                ],
            );
        })
        .build();
    process(meter);
}

/// The process's memory, CPU time, open files and threads (read from `/proc/self` on Linux,
/// where the service runs; not reported elsewhere), and the runtime's live tasks.
fn process(meter: &Meter) {
    let runtime = tokio::runtime::Handle::try_current().ok();
    let _ = meter
        .u64_observable_gauge(model::RUNTIME_TASKS)
        .with_description("Tasks alive on the hub's runtime")
        .with_callback(move |observer| {
            if let Some(runtime) = &runtime {
                let tasks = u64::try_from(runtime.metrics().num_alive_tasks()).unwrap_or(u64::MAX);
                observer.observe(tasks, &[]);
            }
        })
        .build();
    if !cfg!(target_os = "linux") {
        return;
    }
    let _ = meter
        .u64_observable_gauge(model::PROCESS_MEMORY)
        .with_unit("By")
        .with_description("Resident memory")
        .with_callback(|observer| {
            if let Some(bytes) = proc_status("VmRSS:").map(|kib| kib * 1024) {
                observer.observe(bytes, &[]);
            }
        })
        .build();
    let _ = meter
        .u64_observable_gauge(model::PROCESS_THREADS)
        .with_description("Threads")
        .with_callback(|observer| {
            if let Some(threads) = proc_status("Threads:") {
                observer.observe(threads, &[]);
            }
        })
        .build();
    let _ = meter
        .u64_observable_gauge(model::PROCESS_FILES)
        .with_description("Open file descriptors")
        .with_callback(|observer| {
            if let Ok(entries) = std::fs::read_dir("/proc/self/fd") {
                observer.observe(u64::try_from(entries.count()).unwrap_or(u64::MAX), &[]);
            }
        })
        .build();
    let _ = meter
        .f64_observable_counter(model::PROCESS_CPU)
        .with_unit("s")
        .with_description("CPU time, user and system")
        .with_callback(|observer| {
            if let Some((user, system)) = cpu_seconds() {
                observer.observe(user, &[KeyValue::new("cpu.mode", "user")]);
                observer.observe(system, &[KeyValue::new("cpu.mode", "system")]);
            }
        })
        .build();
}

/// A number from `/proc/self/status` after `field` (`VmRSS:` in KiB, `Threads:`).
fn proc_status(field: &str) -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|line| line.starts_with(field))?;
    line[field.len()..].split_whitespace().next()?.parse().ok()
}

/// User and system CPU seconds from `/proc/self/stat` (fields 14 and 15, in clock ticks of 100 a
/// second, Linux's `USER_HZ` on every platform it runs on).
fn cpu_seconds() -> Option<(f64, f64)> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    // The command name may hold spaces; the fields after its closing parenthesis are fixed.
    let fields: Vec<&str> = stat
        .get(stat.rfind(')')? + 2..)?
        .split_whitespace()
        .collect();
    let ticks = |at: usize| fields.get(at)?.parse::<f64>().ok();
    Some((ticks(11)? / 100.0, ticks(12)? / 100.0))
}
