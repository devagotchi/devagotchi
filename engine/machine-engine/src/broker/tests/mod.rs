use super::*;
use tokio::time::sleep;

/// An executable that exits successfully without arguments or input.
fn test_executable() -> PathBuf {
    #[cfg(unix)]
    let executable = dunce::canonicalize("/usr/bin/true").unwrap();
    #[cfg(windows)]
    let executable = system32("hostname.exe");
    executable
}

#[cfg(windows)]
fn system32(name: &str) -> PathBuf {
    let root = std::env::var_os("SystemRoot").expect("SystemRoot is set on Windows");
    dunce::canonicalize(Path::new(&root).join("System32").join(name)).unwrap()
}

/// The platform shell and the argv that makes it run `script`.
fn shell(script: &[&str]) -> (PathBuf, Vec<String>) {
    #[cfg(unix)]
    let (shell, mut args) = (
        dunce::canonicalize("/bin/sh").unwrap(),
        vec!["-c".to_owned()],
    );
    #[cfg(windows)]
    let (shell, mut args) = (system32("cmd.exe"), vec!["/d".to_owned(), "/c".to_owned()]);
    #[cfg(unix)]
    args.push(script.join(" "));
    #[cfg(windows)]
    args.extend(script.iter().map(|part| (*part).to_owned()));
    (shell, args)
}

fn open_broker(directory: &tempfile::TempDir, grants: &[&Path]) -> Arc<Broker> {
    let config = BrokerConfig {
        workspace: directory.path().display().to_string(),
        allowed_executables: grants
            .iter()
            .map(|grant| grant.display().to_string())
            .collect(),
        output_limit_bytes: 65_536,
        max_operations: 8,
        max_concurrent: 4,
        documents: Default::default(),
        default_shell: None,
        exec_policy: ExecPolicy::Granted,
        root_helper: None,
    };
    Broker::open(
        config,
        &devagotchi_ipc::private_test_state(directory.path()),
    )
    .unwrap()
}

/// A granted broker's config holding `max` operations, one running at a time.
fn limited_config(directory: &tempfile::TempDir, grants: &[&Path], max: usize) -> BrokerConfig {
    BrokerConfig {
        workspace: directory.path().display().to_string(),
        allowed_executables: grants.iter().map(|g| g.display().to_string()).collect(),
        output_limit_bytes: 8192,
        max_operations: max,
        max_concurrent: 1,
        documents: Default::default(),
        default_shell: None,
        exec_policy: ExecPolicy::Granted,
        root_helper: None,
    }
}

/// An operation deadline past every bounded wait here (`settle`'s, and an authority's 30 s at
/// most), so an operation whose end the test chooses is never ended by its deadline instead.
const OUTLASTS_THE_TEST_MS: u64 = 60_000;

/// How long a test waits, with the broker's own wait, for an operation to settle or print.
const SETTLES_WITHIN_S: u64 = 20;

fn input(key: &str, executable: &Path, args: Vec<String>) -> StartInput {
    StartInput {
        idempotency_key: key.into(),
        executable: executable.display().to_string(),
        args,
        command: None,
        shell: None,
        cwd: None,
        deadline_ms: 5_000,
        interactive: None,
        combined_output: false,
        caller: None,
    }
}

fn start(
    broker: &Broker,
    key: &str,
    executable: &Path,
    args: Vec<String>,
    deadline_ms: u64,
) -> String {
    broker
        .start(StartInput {
            idempotency_key: key.into(),
            executable: executable.display().to_string(),
            args,
            command: None,
            shell: None,
            cwd: None,
            deadline_ms,
            interactive: None,
            combined_output: false,
            caller: None,
        })
        .unwrap()
        .operation
        .operation_id
}

async fn settle(broker: &Broker, id: &str) -> OperationView {
    settle_within(broker, id, SETTLES_WITHIN_S).await
}

/// Windows PowerShell's first start on a fresh CI image can take tens of seconds.
/// Every test that settles an operation does it with the broker's own wait.
async fn settle_within(broker: &Broker, id: &str, seconds: u64) -> OperationView {
    let deadline = Instant::now() + Duration::from_secs(seconds);
    loop {
        let left = deadline
            .saturating_duration_since(Instant::now())
            .as_millis() as u64;
        let view = broker
            .wait(WaitInput {
                operation_id: id.into(),
                output_after: None,
                timeout_ms: left.clamp(1, MAX_WAIT_MS),
                caller: None,
            })
            .await
            .unwrap();
        if view.state.terminal() {
            return view;
        }
        assert!(
            Instant::now() < deadline,
            "operation did not settle: {view:?}"
        );
    }
}

fn wait_for(id: &str, output_after: Option<u64>, timeout_ms: u64) -> WaitInput {
    WaitInput {
        operation_id: id.into(),
        output_after,
        timeout_ms,
        caller: None,
    }
}

/// A child the test steps through. It prints `first`, then at each gate waits for the file
/// [`Gates::open`] makes before it prints the next word (`second`, then `third`), and exits 0
/// after the last. Nothing in it is timed, so no clock of the broker's (an authority's expiry,
/// an operation's deadline) races it on a loaded machine. A gate left shut ends it after about
/// a minute, with exit 7 and without the next word, so a child that a failed test leaves
/// behind does not outlive it for long.
struct Gates {
    paths: Vec<PathBuf>,
}

impl Gates {
    const WORDS: [&str; 3] = ["first", "second", "third"];

    fn new(directory: &tempfile::TempDir, gates: usize) -> Self {
        assert!((1..Self::WORDS.len()).contains(&gates), "{gates} gates");
        Self {
            paths: (0..gates)
                .map(|gate| directory.path().join(format!("gate-{gate}")))
                .collect(),
        }
    }

    /// The platform shell and the argv that run the child.
    fn child(&self) -> (PathBuf, Vec<String>) {
        #[cfg(unix)]
        {
            let mut script = format!("echo {}", Self::WORDS[0]);
            for (gate, word) in self.paths.iter().zip(&Self::WORDS[1..]) {
                let gate = gate.to_string_lossy().replace('\'', "'\"'\"'");
                script.push_str(&format!(
                    "; i=0; while [ ! -e '{gate}' ]; do [ $i -lt 3000 ] || exit 7; i=$((i+1)); /bin/sleep 0.02; done; echo {word}"
                ));
            }
            shell(&[script.as_str()])
        }
        // cmd has no loop that breaks, so each gate is a bounded `for /l` whose body exits the
        // shell from the last word, and falls through to `exit 7` when its count runs out.
        // PING (by full path: the operation's environment is cleared, so cmd has no PATH)
        // waits the second between looks.
        #[cfg(windows)]
        {
            let ping = system32("PING.EXE").display().to_string();
            let mut rest = vec!["exit".to_owned(), "0".to_owned()];
            for (gate, path) in self.paths.iter().enumerate().rev() {
                let mut step: Vec<String> = vec![
                    "(for".into(),
                    "/l".into(),
                    format!("%{}", char::from(b'a' + gate as u8)),
                    "in".into(),
                    "(1,1,60)".into(),
                    "do".into(),
                    "@if".into(),
                    "exist".into(),
                    path.display().to_string(),
                    "(echo".into(),
                    format!("{}&", Self::WORDS[gate + 1]),
                ];
                step.extend(rest);
                step.last_mut().expect("the rest ends the step").push(')');
                step.extend([
                    "else".into(),
                    ping.clone(),
                    "-n".into(),
                    "2".into(),
                    "127.0.0.1".into(),
                    ">nul)&".into(),
                    "exit".into(),
                    "7".into(),
                ]);
                rest = step;
            }
            let mut line = vec!["echo".to_owned(), format!("{}&", Self::WORDS[0])];
            line.extend(rest);
            shell(&line.iter().map(String::as_str).collect::<Vec<_>>())
        }
    }

    /// Let the child past gate `gate`.
    fn open(&self, gate: usize) {
        std::fs::write(&self.paths[gate], b"open").unwrap();
    }
}

/// Wait, with the broker's own wait, until the operation has printed `text`. An operation that
/// settles without printing it fails at once, with what it did print.
async fn until_printed(broker: &Broker, id: &str, text: &str) {
    let deadline = Instant::now() + Duration::from_secs(SETTLES_WITHIN_S);
    loop {
        let page = broker
            .read(ReadInput {
                operation_id: id.into(),
                cursor: 0,
                max_bytes: MAX_OUTPUT_PAGE_BYTES,
                caller: None,
            })
            .unwrap();
        let printed: String = page
            .frames
            .iter()
            .map(|frame| frame.text.as_str())
            .collect();
        if printed.contains(text) {
            return;
        }
        let left = deadline
            .saturating_duration_since(Instant::now())
            .as_millis() as u64;
        assert!(
            left > 0 && !page.operation.state.terminal(),
            "{text:?} was not printed; printed {printed:?}: {:?}",
            page.operation
        );
        broker
            .wait(wait_for(
                id,
                Some(page.latest_sequence),
                left.clamp(1, MAX_WAIT_MS),
            ))
            .await
            .unwrap();
    }
}

fn output_text(broker: &Broker, id: &str) -> String {
    let page = broker
        .read(ReadInput {
            operation_id: id.into(),
            cursor: 0,
            max_bytes: MAX_OUTPUT_PAGE_BYTES,
            caller: None,
        })
        .unwrap();
    page.frames
        .iter()
        .map(|frame| frame.text.as_str())
        .collect()
}

mod access;
mod capabilities;
mod documents;
mod documents_docx;
mod documents_read_file;
mod file_mutations;
mod interactive;
mod lifecycle;
mod prompts;
mod read_handles;
mod retry;
mod searches;
mod settings;
mod shells;
mod waits;

mod processes;

mod remote;
mod remote_control;
mod remote_files;
mod remote_observation;
#[cfg(unix)]
mod root_steps;
