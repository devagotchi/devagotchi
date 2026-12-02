# macOS machines: a Mac joins and works like a Linux or Windows machine

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: the operator, 2026-12-01: Desktop Commander parity covered and confirmed;
  a Mac cannot be added today (the broker reports `unsupported_platform`).
- PR: not_created
- Objective: a Mac (Apple silicon and Intel) joins a hub with one line, approved in the browser,
  starts with the computer, and runs every machine tool, documents included.
- Non-goals: a Mac App Store or `.pkg` installer; Developer ID signing and notarization
  (only needed for browser downloads; MAC7 decides); running before anyone logs in (that
  needs a root LaunchDaemon, as linger needs root on Linux).
- Related: [desktop-commander-parity.md](desktop-commander-parity.md),
  [free-edition.md](free-edition.md) D2 (one line, no sudo), [documents.md](documents.md).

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
  after any post-link `strip`. (Apple's documentation is cited from memory; checked at MAC7.)
- **CI:** `macos-latest` runs only the core job on main (build and nextest, with no broker
  compiled); e2e and host-install leave macOS out.

## Milestones (each merges on its own)

| Milestone | Task | Acceptance evidence | State |
|---|---|---|---|
| MAC1 | **A POSIX core, no behaviour change:** split `execution/platform/linux.rs` into a POSIX part (spawn, `setsid`, `killpg`, `waitid`, detached) and a procfs/pidfd part; per-OS errnos in `links_unsupported`; `Termination`, `O_NONBLOCK` in `files/checked` and the `close_range` fallback for all of `cfg(unix)` | Linux and Windows CI green, no test changed | pending |
| MAC2 | **The macOS provider:** `execution/platform/macos.rs` (kqueue exit, `proc_listpids`, `F_GETPATH`), the gates above widened to `target_os = "macos"`; terminal sessions and documents refuse `unsupported_platform` until MAC3 and MAC4 | the provider's tests and the broker tests pass on `macos-latest`; `one_binary.rs`'s "no broker" test flipped | pending |
| MAC3 | **Terminal sessions:** `macos/terminal.rs` (`/dev/ptmx`, `TIOCSCTTY`, `ptsname`, EIO at the end) | the interactive broker tests on macOS | pending |
| MAC4 | **The bounded child:** `bounded/macos.rs`, a `phys_footprint` watchdog plus `RLIMIT_CPU`/`RLIMIT_CORE`; documents enabled | `bounded/tests.rs` (the memory cap included) and `documents_broker.rs` on macOS | pending |
| MAC5 | **Install and update:** `deploy/macos/install-devagotchi.sh` (LaunchAgents for the broker and link, `launchctl bootstrap`/`bootout`, POSIX sh); the updater's macOS branch | a macOS install check in CI: install, broker and link running, uninstall | pending |
| MAC6 | **The hub:** a Darwin branch in `add.sh`/`join.sh` (`shasum`, no `xz`, `*-apple-darwin` archives), `MACHINE_OS` and the workflows' OS lists | `machines/join/tests.rs` covers the macOS script | pending |
| MAC7 | **Release:** `aarch64-apple-darwin` and `x86_64-apple-darwin` in `dist-workspace.toml`, the install check and staging lists, an ad-hoc `codesign` verified with `codesign --verify`; Developer ID and notarization decided here | the install check green on `macos-latest` and an Intel runner | pending |
| MAC8 | **End to end:** macOS in the e2e matrix (`tests/e2e.py --no-hub`, `tests/file_mutation_concurrency.py`) | green on macOS | pending |

## Risks

- **Case-insensitive APFS:** a path that differs only in case names the same file; the grant
  and `opened_path` comparisons get a test for it (MAC2).
- **The memory watchdog polls:** a fast allocation can overshoot between polls; the interval
  is set by measurement, and `RLIMIT_CPU` stays the backstop.
- **No macOS hardware here:** every macOS claim is proven only by CI's macOS runners.

## Verification receipts

None yet.

## Delivery

Planned 2026-12-01, after DOC6. MAC1 can start on Linux and Windows CI alone.
