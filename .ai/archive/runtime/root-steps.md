---
status: done
area: runtime
kind: plan
updated: 2026-12-06
---

# Root steps: the AI asks, the person approves with a passkey, it runs once as root

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json) (alpha = pre-release)
- Issue / request: Desktop Commander parity C6 ([desktop-commander-parity.md](../machine-engine/desktop-commander-parity-plan.md)),
  from the operator's 24 October session: deploying the hub, making boards, changing the identity
  provider each needed root (`pct`, `incus`, `systemctl`), done over root SSH. Ruled as packet 23c
  ([product-and-platform-plan.md](../../../docs/product-and-platform-plan.md) row 23c, "PAM, both
  halves", 2026-10-27) and decision 2 (approvals ask what the account chose; the default asks a
  passkey for root steps). Ordered on 2026-12-06: "Close C6, C7, C8 and C10".
- PR: #357
- Branch / baseline: `increment-357/root-steps`, rebased on main `90e432f8` (C7 merged).
- Objective: an AI asks to run one command as root on a machine; the person sees the exact command
  on their phone and approves it with a passkey; the machine runs it once as root through a
  privileged helper that believes only the hub's signature, and every step is recorded.
- Non-goals:
  - Decision 2's other settings (a plain tap, a passkey for every approval, experimental full
    access): increment 32e. A root step always takes a passkey until then.
  - The helper on Windows (a service as SYSTEM) and macOS (a LaunchDaemon). Linux only: the
    servers where root steps were needed.
  - A machine the hub reaches by local socket instead of a link, and the local tier
    (`devagotchi mcp` without a hub): no hub, no one to approve.
  - Root operations that stay open (`operation_start` as root, a terminal as root), and file
    tools as root. `run` as root covers `install`, `tee` and `systemctl`.
  - The board record of B10 (seen, running, verified, done, rolled back): not built for any
    approval yet.
- Related: [desktop-commander-user-evidence.md](../../../docs/desktop-commander-user-evidence.md)
  §11 and the evening's table; [security-baseline.md](../../../docs/security-baseline.md) ("root
  goes only through an approved step"); [spec-machine-update.md](../../../docs/spec-machine-update.md)
  (the root updater, the one root process before this).

## 1. Why a signature, and not the broker's word

Everything an AI runs through the broker runs as the broker's account (`exec_policy account`),
and the broker believes any process of that account on its socket (`platform/ipc`, same user).
So a helper that ran what the broker relayed would give root to anything the AI can run. The
helper believes one thing only: a statement the hub signed after a person approved it, naming
this hub, this machine, the exact command, once, before it expires. The broker and the link only
carry it.

## 2. The flow

1. **Asking.** `run` takes `as_root: true`. The hub builds the step: the command line through
   `/bin/sh -c` (or `/bin/bash` with `shell: "bash"`), the directory (absolute; `/` by default),
   the time limit. It refuses at once, before anyone is asked, when the machine is not the
   account's, is not linked, or its broker answers that no root helper is ready for this hub
   (`root_helper_missing`, with how to install it). Otherwise it records a waiting step, sends
   "Root step waiting" to the account's phones (the machine and the client, never the command
   text, as every push), and waits up to `wait_seconds`. Still waiting: `approval_pending` with
   the page; the same call again waits again. Denied: `approval_denied`.
2. **Approving.** `/machines/root-steps/{id}` shows the exact command, shell, directory, machine,
   client, when it was asked and its time limit. "Approve with passkey" asks the browser for an
   assertion whose challenge the hub made for this account and this step's digest; the hub checks
   it as it checks a sign-in (spent once, the counter, the passkey is this account's) and signs
   the step. "Deny" is a plain post. Only the step's own account decides; another sees 404. A
   signed-in session alone approves nothing.
3. **Signing.** The hub's root-step key: Ed25519, kept in `hub_secrets` (`root_step_key`), made on
   first use; its public half at `/machines/root-steps/key`. The statement (`RootStep`, in
   `platform/contracts`) names: format, step id, the hub (SHA-256 of its public URL, as grant
   origins do), the machine and its enrollment generation, the account, the client, the argv, the
   directory, the time limit, when approved, and when it stops being startable (10 minutes later).
   The signature covers a fixed prefix and the statement's exact bytes.
4. **Running.** The hub sends `RemoteRequest::RootStep { step, wait_ms }` over the link; the broker
   relays it to the helper's socket. The helper checks the signature under the key it pinned at
   install, the hub and the machine it pinned, that the step is startable now, and that it never
   saw the id. It records the id durably before it starts the command, then runs it as root with a
   fixed environment (`PATH`, `HOME=/root`, `LANG=C.UTF-8`), stdin empty, stdout and stderr on one
   pipe (in the order written), in its own process group, which it kills at the time limit. It
   keeps the result an hour: the same step sent again waits for it or answers it, and never runs
   it twice.
5. **Recording.** On the account's chain: `root_step.requested`, `root_step.approved` (with the
   passkey's id), `root_step.denied`, `root_step.ran` (the exit code). The hub's audit line for
   `run`, as for any call. The helper writes each step it starts and ends to its log (journald):
   the id, account, client, argv, exit code.
6. **Installing.** `install-devagotchi.sh --root-helper`, as root, system scope, on a machine
   already joined: fetches the hub's key over TLS and prints its fingerprint, writes
   `/etc/devagotchi/root-helper.json` (hub, machine, key, the broker account's uid and gid),
   the unit `devagotchi-root-helper.service` (root), and points the broker at the socket
   `/run/devagotchi-root-helper/helper.sock` (root and the broker account's group, 0660, in a
   0750 directory). `--remove-root-helper` takes it all away. Installing it is the person's own
   root act: the one step that cannot come through the hub.

## 3. What each attacker gets

| Who | What they hold | What stops them |
|---|---|---|
| Code the AI runs, as the broker's account | the helper's socket | no hub signature: refused. A signed step it saw: runs once only, the person's own step |
| Someone with the person's hub session (a stolen cookie) | the approval page | approving needs a passkey assertion made for that step |
| A hub page shown a different command | the person's tap | the page, the digest and the signature are made from the one stored row |
| The other machines of the account | their own helper | each helper pinned its own machine name: a step for another is refused |
| A hub whose key leaked, or a hostile hub | the key | root on every machine that pinned it: the same trust as giving the hub root. The helper's log on the machine records each step; a new key means re-running the installer |

## Milestones and tasks

| Milestone | Task | Dependencies | Acceptance evidence | State |
|---|---|---|---|---|
| R1 | This plan; parity row C6 restated | ruling 23c, decision 2 | merged with R2 | built |
| R2 | Contracts: `RootStep`, its signing message, the helper's request and answer, `RemoteRequest::RootHelper`/`RootStep` | R1 | contract tests: round trip, the message is the exact bytes | built: `root_steps::tests` (3) |
| R3 | The helper (`runtime/root-helper`, `devagotchi root-helper`): config, check, journal of ids, run, socket for one peer uid | R2 | helper tests: runs once; the same step answers its result; forged, other hub, other machine, expired, relative argv refused; another uid refused; time limit kills the group; order kept | built: `runtime/root-helper` (10, Linux), `platform/ipc` helper socket (5, Linux), `bounded::tests::tail` (4, Linux) |
| R4 | The broker relays: `root_helper` in `broker.json`; `RootHelper` asks the helper what it pinned | R2, R3 | broker tests against a helper on a test socket | built: `broker::tests::root_steps` (2, Linux) |
| R5 | The hub: `machine_root_steps`, the key, the confirm ceremony, `run` with `as_root`, the page, the push, the chain events | R2 | hub tests with the software authenticator, end to end through the helper's own check | built: `machines::root_steps::tests` (9; on Linux the approved step runs and answers its output) |
| R6 | Installer: `--root-helper`, `--remove-root-helper` | R3, R5 | deploy test (Linux) | built: `--root-helper`, `--remove-root-helper`; `root-helper install` pins only a key page naming its own URL (config tests); not yet run on a real host |
| R7 | Proven on the operator's machine: C12's evening, the hub deployed with root steps | R1 to R6 | the operator's run | not started |

## Risks and approved decisions

- Approved: the flow and the passkey default (ruling 23c, decision 2, 2026-10-27).
- Chosen here, inside that ruling: the helper believes only the hub's signature; Linux first;
  10 minutes to start an approved step; one hour of results kept; a key change means re-running
  the installer (no rotation protocol yet).
- Risk: an AI asks for many root steps and the person approves without reading. The page shows
  the exact command large and first; nothing approves in bulk.

## Validation

`cargo test -p devagotchi-contracts -p devagotchi-root-helper -p devagotchi-machine-engine`,
the hub suite against Postgres, `devagotchi-bebop --test workspace`, codegen check, the e2e.

## Delivery

Implementation: built. Validation: Windows, every default member (49 suites), bebop, codegen, the e2e; Linux in Docker, the Unix parts and the hub flow. Push and PR: #357. Not merged. **DELIVERY INCOMPLETE**
