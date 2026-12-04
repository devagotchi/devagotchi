//! Real children on the real OS. Each test starts this test binary again as the child, with
//! [`MODE`] naming what the child does (`the_child_these_tests_start`, an ignored test that
//! only these tests run), so no other program is needed on Linux, macOS or Windows.

use super::*;
use std::io::{Read, Write};
use tokio::time::Instant;

/// What the child does: `echo`, `spin`, `allocate` or `flood`.
const MODE: &str = "DEVAGOTCHI_TEST_BOUNDED_CHILD";
const MIB: u64 = 1024 * 1024;
/// The children's memory cap: room for the test harness's own threads and allocator arenas,
/// and an eighth of what `allocate` asks for.
const MEMORY: u64 = 512 * MIB;
const LONG: Duration = Duration::from_secs(60);

fn child_test() -> String {
    let module = module_path!().split_once("::").unwrap().1;
    format!("{module}::the_child_these_tests_start")
}

async fn run(
    mode: &str,
    stdin: &[u8],
    deadline: Duration,
    stdout_limit: usize,
) -> Result<Finished, BoundedFailure> {
    let program = std::env::current_exe().unwrap();
    let args: Vec<OsString> = [
        "--exact",
        &child_test(),
        "--ignored",
        "--nocapture",
        "--test-threads=1",
        "--quiet",
    ]
    .into_iter()
    .map(OsString::from)
    .collect();
    let env = [(OsString::from(MODE), OsString::from(mode))];
    run_bounded(BoundedChild {
        program: &program,
        args: &args,
        env: &env,
        stdin,
        memory_bytes: MEMORY,
        deadline,
        stdout_limit,
    })
    .await
}

/// The parent is healthy after a child failed: the next child runs and answers.
async fn the_next_child_answers() {
    let answer = run("echo", b"next", LONG, 64 * 1024).await.unwrap();
    assert!(String::from_utf8_lossy(&answer.stdout).contains("echo:txen"));
}

#[tokio::test]
async fn a_normal_child_reads_its_stdin_and_its_output_comes_back() {
    let answer = run("echo", b"hello child", LONG, 64 * 1024).await.unwrap();
    let out = String::from_utf8_lossy(&answer.stdout);
    assert!(out.contains("echo:dlihc olleh"), "{out}");
}

#[tokio::test]
async fn a_child_past_its_deadline_is_killed_and_reported_as_a_timeout() {
    let began = Instant::now();
    let failure = run("spin", b"", Duration::from_secs(2), 64 * 1024)
        .await
        .unwrap_err();
    assert!(failure.is_timeout(), "{failure:?}");
    let took = began.elapsed();
    assert!(took >= Duration::from_secs(2), "{took:?}");
    assert!(took < Duration::from_secs(30), "{took:?}");
    the_next_child_answers().await;
}

#[tokio::test]
async fn a_child_past_its_memory_cap_fails_and_is_not_a_timeout() {
    let failure = run("allocate", b"", LONG, 64 * 1024).await.unwrap_err();
    assert!(
        matches!(failure, BoundedFailure::Failed { .. }),
        "{failure:?}"
    );
    the_next_child_answers().await;
}

#[tokio::test]
async fn a_child_that_writes_past_its_output_cap_is_stopped() {
    let failure = run("flood", b"", LONG, 64 * 1024).await.unwrap_err();
    assert!(
        matches!(failure, BoundedFailure::OutputTooLarge),
        "{failure:?}"
    );
    the_next_child_answers().await;
}

#[tokio::test]
async fn a_program_that_does_not_exist_fails_to_start() {
    let missing = std::env::temp_dir().join("devagotchi-no-such-program.exe");
    let failure = run_bounded(BoundedChild {
        program: &missing,
        args: &[],
        env: &[],
        stdin: b"",
        memory_bytes: MEMORY,
        deadline: LONG,
        stdout_limit: 1024,
    })
    .await
    .unwrap_err();
    assert!(matches!(failure, BoundedFailure::Start(_)), "{failure:?}");
}

/// Not a test of its own: the child the tests above start (see the module docs). Run alone
/// it has no [`MODE`] and fails, so it never passes without doing what it was started for.
#[test]
#[ignore = "the child the bounded-child tests start; it fails when run on its own"]
fn the_child_these_tests_start() {
    let mode = std::env::var(MODE)
        .unwrap_or_else(|_| panic!("{MODE} names what this child does; the tests above set it"));
    let mut out = std::io::stdout();
    match mode.as_str() {
        "echo" => {
            let mut input = Vec::new();
            std::io::stdin().read_to_end(&mut input).unwrap();
            input.reverse();
            out.write_all(b"echo:").unwrap();
            out.write_all(&input).unwrap();
            out.flush().unwrap();
        }
        "spin" => loop {
            std::hint::spin_loop();
        },
        #[cfg(not(target_os = "macos"))]
        "allocate" => {
            // Eight times the cap: refused under it (the allocation fails and the process
            // aborts), and only reserved, never touched, if the cap were missing.
            let held = std::hint::black_box(Vec::<u8>::with_capacity((8 * MEMORY) as usize));
            println!("allocated {} bytes", held.capacity());
        }
        // macOS caps the memory in use, not the address space (`macos.rs`): this child uses
        // what it takes, 16 MiB at a time, up to eight times the cap, and is killed on the way.
        #[cfg(target_os = "macos")]
        "allocate" => {
            let mut held = Vec::new();
            for _ in 0..(8 * MEMORY / (16 * MIB)) {
                let mut chunk = vec![0u8; (16 * MIB) as usize];
                chunk.fill(0xa5);
                held.push(std::hint::black_box(chunk));
            }
            println!("allocated {} chunks", held.len());
        }
        "flood" => {
            let chunk = vec![b'x'; 64 * 1024];
            while out.write_all(&chunk).is_ok() {}
        }
        other => panic!("{MODE}={other} is not a child mode"),
    }
}
