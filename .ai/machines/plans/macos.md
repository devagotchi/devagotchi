---
status: implemented
category: machines
type: plan
updated: 2026-12-25
---

# macOS machines: a Mac joins and works like a Linux or Windows machine

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: the operator, 2026-12-01: Desktop Commander parity covered and confirmed;
  a Mac cannot be added today (the broker reports `unsupported_platform`).
- PR: not_created
- Objective: a Mac (Apple silicon and Intel) joins a hub with one line, approved in the browser,
  starts with the computer, and runs every machine tool, documents included.
- Non-goals: a Mac App Store or `.pkg` installer; Developer ID signing and notarization
  (only needed for browser downloads; MAC7 decided against them, below); running before anyone logs in (that
  needs a root LaunchDaemon, as linger needs root on Linux).
- Related: [desktop-commander-parity.md](desktop-commander-parity-plan.md),
  [free-edition.md](../../product/plans/free-edition.md) D2 (one line, no sudo), [documents.md](documents-plan.md).

## What was found (main at 0d53769)

- **Gated to Linux and Windows:** `engine/machine-engine/src/lib.rs:11-22` (broker, execution,
  files, journal, launch, trace), its Cargo dependencies (`Cargo.toml:30`), the provider
  (`execution/platform.rs`), the bounded child (`platform/bounded/mod.rs`), `opened_path`
  (`platform/file_path.rs`), the service (`service/mod.rs`, `service/background.rs`), the
  wrapper's local broker (`runtime/devagotchi/src/{main,start}.rs`) and the updater
  (`runtime/link/src/update/handoff.rs`).
- **Already POSIX and portable:** the IPC crate (`cfg(unix)`, builds on macOS today; macOS
  `sun_path` is 104 bytes and `/var` is a symlink to `/private/var`), file identity, the
  journal, output pipes, cap-std, sysinfo, reqwest with rustls, `setsid`, process groups,
  `kill(-pgid)`, `waitid`.
- **Linux-only in the provider:** pidfd (macOS: kqueue `EVFILT_PROC`/`NOTE_EXIT`), `/proc`
  for group membership (macOS: `proc_listpids`, `getsid`, `proc_pidinfo`), `SYS_close_range`
  (keep the `fcntl` loop), `/proc/self/fd` for `opened_path` (macOS: `fcntl F_GETPATH`, which
  returns `/private/...` and the on-disk case).
- **The memory cap does not hold on macOS:** XNU accepts `RLIMIT_AS` but does not enforce it.
  The bounded child needs a watchdog on `proc_pid_rusage(RUSAGE_INFO_V4).ri_phys_footprint`
  that kills the group past the cap (`RLIMIT_CPU` and `RLIMIT_CORE` do hold).
- **Silently wrong today:** `files/write/mod.rs` `links_unsupported` uses Linux's errno
  `[1, 95]` for all of `cfg(unix)`; macOS's are 45 (`ENOTSUP`) and 102 (`EOPNOTSUPP`).
- **Install and join:** `add.sh` and `join.sh` refuse anything but Linux and need
  `sha256sum` and `xz`, which stock macOS lacks (`shasum -a 256`; bsdtar unpacks `.xz`).
  The Linux installer uses systemd, `loginctl`, `runuser`, GNU `find` and bash 4 (macOS ships
  bash 3.2). A Mac's equivalent is a LaunchAgent (`~/Library/LaunchAgents`, `RunAtLoad`,
  `KeepAlive`, `AbandonProcessGroup`) loaded with `launchctl bootstrap gui/$UID`.
- **Release:** `dist-workspace.toml` has no `*-apple-darwin` targets; `install-check.yml`,
  `tests/install_check.py`, `scripts/stage-downloads.sh` and `scripts/lay-down-dist.sh` list
  targets by hand. `curl` sets no quarantine attribute, so a curl-piped install is not
  stopped by Gatekeeper; Apple silicon binaries need at least an ad-hoc signature, renewed
  after any post-link `strip`. (Apple's documentation is cited from memory; at MAC7 it was
  not checked against Apple's pages either, since nothing here could fetch them: the release
  run's `codesign --verify` and the install check on both Macs are the evidence.)
- **CI:** `macos-latest` runs only the core job on main (build and nextest, with no broker
  compiled); e2e and host-install leave macOS out.

## Milestones (each merges on its own)

| Milestone | Task | Acceptance evidence | State |
|---|---|---|---|
| MAC1 | **A POSIX core, no behaviour change:** split `execution/platform/linux.rs` into a POSIX part (spawn, `setsid`, `killpg`, `waitid`, detached) and a procfs/pidfd part; per-OS errnos in `links_unsupported`; `Termination`, `O_NONBLOCK` in `files/checked` and the `close_range` fallback for all of `cfg(unix)` | Linux and Windows CI green, no test changed | built on the solo-release branch (B2); proven only by CI's macOS runner, which has not run it yet |
| MAC2 | **The macOS provider:** `execution/platform/macos.rs` (kqueue exit, `proc_listpids`, `F_GETPATH`), the gates above widened to `target_os = "macos"`; terminal sessions and documents refuse `unsupported_platform` until MAC3 and MAC4 | the provider's tests and the broker tests pass on `macos-latest`; `one_binary.rs`'s "no broker" test flipped | built on the solo-release branch (B2); proven only by CI's macOS runner, which has not run it yet |
| MAC3 | **Terminal sessions:** `macos/terminal.rs` (`/dev/ptmx`, `TIOCSCTTY`, `ptsname`, EIO at the end) | the interactive broker tests on macOS | built on the solo-release branch (B2); proven only by CI's macOS runner, which has not run it yet |
| MAC4 | **The bounded child:** `bounded/macos.rs`, a `phys_footprint` watchdog plus `RLIMIT_CPU`/`RLIMIT_CORE`; documents enabled | `bounded/tests.rs` (the memory cap included) and `documents_broker.rs` on macOS | built on the solo-release branch (B2); proven only by CI's macOS runner, which has not run it yet |
| MAC5 | **Install and update:** `deploy/macos/install-devagotchi.sh` (LaunchAgents for the broker and link, `launchctl bootstrap`/`bootout`, POSIX sh); the updater's macOS branch | a macOS install check in CI: install, broker and link running, uninstall | built on the solo-release branch (B3); proven only by CI's macOS runners, which have not run it yet |
| MAC6 | **The hub:** a Darwin branch in `add.sh`/`join.sh` (`shasum`, no `xz`, `*-apple-darwin` archives), `MACHINE_OS` and the workflows' OS lists | `machines/join/tests.rs` covers the macOS script | built (B3); the script-text tests pass on Windows; the scripts themselves run only on CI's Mac |
| MAC7 | **Release:** `aarch64-apple-darwin` and `x86_64-apple-darwin` in `dist-workspace.toml`, the install check and staging lists, an ad-hoc `codesign` verified with `codesign --verify`; Developer ID and notarization decided here | the install check green on `macos-latest` and an Intel runner | built (B3); decided: ad-hoc only, no Developer ID or notarization (below); proven only by a release run and its install check |
| MAC8 | **End to end:** macOS in the e2e matrix (`tests/e2e.py --no-hub`, `tests/file_mutation_concurrency.py`) | green on macOS | built (B3); proven only by CI's macOS runner |

## Risks

- **Case-insensitive APFS:** a path that differs only in case names the same file; the grant
  and `opened_path` comparisons get a test for it (MAC2).
- **The memory watchdog polls:** a fast allocation can overshoot between polls; the interval
  is set by measurement, and `RLIMIT_CPU` stays the backstop.
- **No macOS hardware here:** every macOS claim is proven only by CI's macOS runners.

## What B2 built (MAC1 to MAC4)

- **Layout:** `execution/platform/posix/` is the POSIX core (`mod.rs`: the group, `waitid`
  with `WNOWAIT`, `kill(-pgid)`, the shell, detached processes with the `fcntl` close loop
  wherever `close_range` is missing; `terminal.rs`: the pseudo-terminal, its name from
  `ptsname_r` on Linux and `TIOCPTYGNAME` on macOS; `tests.rs`: the detached process and a
  program on the terminal, on both). `linux.rs` keeps pidfd and /proc; `macos/` holds kqueue
  and libproc; `bounded/macos.rs` the bounded child. MAC1 moved the detached-process test from
  `linux/tests.rs` to `posix/tests.rs` (its Linux lines unchanged); no other test changed.
- **Exits on macOS:** a kqueue per watched process (`EVFILT_PROC`, `NOTE_EXIT`, `EV_ONESHOT`)
  registered with tokio. The event can come a moment before `waitid` sees the exit, so the
  root is then looked at every millisecond; while it runs, every 250 ms besides, so an exit the
  filter missed is still seen. A zombie in `proc_pidinfo` counts as exited, besides `waitid`.
- **Members on macOS:** `proc_listpgrppids` for a group, `proc_listallpids` and `getsid` for a
  session; `getpgid`/`getsid` decide membership and `SZOMB` excludes the exited. With no pidfd,
  a session's member is signalled by number right after its check (as Linux without pidfd).
- **`opened_path` on macOS:** `fcntl(F_GETPATH)`, which answers the real path (`/private/var`,
  the case on disk), the form `canonicalize` gives. A name differing only in case, or another
  hard link of the file, is refused as a changed file when compared with a path that is not
  canonical: refused, never followed.
- **Memory cap on macOS:** `RLIMIT_CPU` and `RLIMIT_CORE` as on Linux; no `RLIMIT_AS`. A
  watchdog in the broker adds up `ri_phys_footprint` (`proc_pid_rusage`, `RUSAGE_INFO_V4`)
  over the child's group every 20 ms and sends the group SIGKILL past the cap. The memory
  test's child on macOS writes what it takes, 16 MiB at a time (an untouched reservation has
  no footprint).
- **Gates widened to macOS:** machine-engine `lib.rs` and its target dependencies,
  `service/` (the broker serves, `devagotchi mcp` starts one in the background), the
  wrapper's `main.rs` and `start.rs`, the documents tests, the interactive broker tests, the
  background-start tests; `one_binary.rs`'s "no broker" test now runs only off Linux, macOS
  and Windows, and its "starts this user's broker" test runs on macOS. The link's updater
  handoff stays Linux and Windows until MAC5 (B3 widened it).
- **New macOS tests:** `macos/tests.rs` (the provider: exit events, members outliving the
  root, termination, the SIGTERM grace, leaving the group by setsid through perl, a session
  with a group of its own), `posix/tests.rs` (detached, terminal), `files/checked/tests.rs`
  (`/private/var` and the disk case), `bounded/tests.rs` (the watchdog through the existing
  memory-cap test).

## What B3 built (MAC5 to MAC8)

- **MAC5, the installer:** `deploy/macos/install-devagotchi.sh`, POSIX sh, for the user who
  runs it only (root refused). Binaries in `~/.local/share/devagotchi/versions/<version>`,
  `current` swapped with `mv -h` (a plain `rm` and `mv` where `mv` lacks `-h`), `devagotchi` on
  `~/.local/bin`; config and state where the wrapper looks (`~/.config/devagotchi`,
  `~/.local/state/devagotchi*`). LaunchAgents `com.devagotchi.broker` and, once joined,
  `com.devagotchi.link` (`RunAtLoad`, `KeepAlive`, `AbandonProcessGroup`, `Umask` 077, a PATH
  with Homebrew's directories, logs in `~/Library/Logs/devagotchi`), loaded with
  `launchctl bootstrap gui/<uid>`; a changed plist is booted out and bootstrapped again, changed
  binaries `kickstart -k`, nothing changed leaves the pid. The link runs through the installer's
  `--run-link` wrapper, which unloads the agent when the link exits 2 (refused), as
  `RestartPreventExitStatus=2` on Linux. Over SSH with no GUI session they run in the
  background instead and the agents wait for the next login. `shasum -a 256`; bsdtar unpacks
  `.xz`; Apple silicon refuses a binary whose signature does not verify. `--uninstall` boots
  every agent out and removes its plist.
- **MAC5, the one line:** the release's `install-devagotchi.sh` checks `uname -s` first: on
  Darwin it fetches `install-devagotchi-macos.sh` from the same release, checks it against
  `SHA256SUMS` with `shasum` and runs it with `sh` (in a checkout, the file in `deploy/macos`).
  A pipe's stdin is replaced by the terminal, as on Linux.
- **MAC5, the updater:** `handoff.rs` treats macOS as Linux (the request file, the log in
  `<prefix>/update/`, the prefix from the canonical executable: macOS's `current_exe` names
  `current/devagotchi`); `files()` names `devagotchi-<arch>-apple-darwin.tar.xz` and
  `install-devagotchi-macos.sh`. `com.devagotchi.update` watches the request (`WatchPaths`,
  `RunAtLoad`) and runs the installed installer's `--apply-update`, which rolls back to the
  previous version directory and says why in the log; the run it starts leaves the update
  agent itself alone.
- **MAC5, the check:** `deploy/macos/ci-install-check.sh` (host-install's `macos-15` leg):
  install, the plists' keys, a real operation, kill -9, a re-run that keeps the pid, an
  upgrade, the link joining a hub on Homebrew's Postgres (`tests/throwaway_postgres.sh` on
  Darwin) and a job through it, the link's kill -9, an update and a broken one rolled back, a
  revoke that leaves the link unloaded, uninstall.
- **MAC6, the hub:** `add.sh` and `join.sh` branch on `uname -s`: Darwin takes
  `install-devagotchi-macos.sh` and the `*-apple-darwin` archive (Rosetta's shell counts as
  Apple silicon), checks both with `shasum`, needs no `xz` or bash, and refuses root on a Mac;
  Linux is unchanged. The hub fills `@SHA_INSTALLER_MACOS@`, `@SHA_MACOS_AARCH64@` and
  `@SHA_MACOS_X86_64@`. `MACHINE_OS` gains `macos` (its words in `messages.json`; the "no Mac"
  note is gone); a Mac step needs both shell installers and a Mac archive; "Connect a Mac"
  has steps. `machine_add`'s `linux` line is the Mac's too (one line).
- **MAC7, the release:** `dist-workspace.toml` builds `aarch64-apple-darwin` on `macos-15` and
  `x86_64-apple-darwin` on `macos-15-intel`. `scripts/macos-sign-archives.sh` (release.yml,
  before the attestation) re-signs every Mach-O file in the macOS archives ad hoc after dist's
  strip, checks it with `codesign --verify --strict`, repacks the same entries and rewrites
  the `.sha256` and dist's manifest. The staging and lay-down lists, `install_check.py`'s
  TRIPLES and `install-check.yml` (`macos-15`, `macos-15-intel`) carry both. **Decided: no
  Developer ID signing or notarization.** `curl` sets no quarantine attribute, so the one line
  is never assessed by Gatekeeper; only a copy downloaded with a browser is quarantined, and
  nothing here is installed that way. Revisit if a `.pkg` or a browser download is offered.
- **MAC8, end to end:** `ci.yml` runs `e2e (macos-15)` on main: `tests/e2e.py --no-hub` and
  `tests/file_mutation_concurrency.py` (the account-backed file journey needs Postgres and
  stays off it); `host-install (macos-15)` runs the installer check above.
- **Not built:** a LaunchDaemon (running before anyone logs in); the hub on macOS.

## Verification receipts

B2 was built on Windows with no Mac at hand: its macOS code is proven only when CI's
`macos-latest` runner runs it (the solo release's one CI run); see the solo-release plan.

- 2026-12-02, compile only, on Windows: `cargo +1.97.1 check --ignore-rust-version
  --all-targets` for `aarch64-apple-darwin` (`-p devagotchi-machine-engine` and
  `-p devagotchi`) and for `aarch64-unknown-linux-gnu` (`-p devagotchi-machine-engine`), with
  the C compiler and archiver replaced by a stand-in that writes empty outputs (`check` links
  nothing). All finished with no warning or error in the changed crates. No macOS or Linux
  test ran.

## Delivery

Planned 2026-12-01, after DOC6. MAC1 to MAC4 built 2026-12-02 on
`increment-333/fonts-embedded-one-install` (the solo release's B2), not pushed. MAC5 to MAC8
built 2026-12-02 on the same branch (B3), not pushed: every macOS claim above waits for CI's
macOS runners, and the release legs (signing, the install check on both Macs) for a release
run.
