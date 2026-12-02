# The solo release: every remaining item, built on one branch, tested once

- Contract: DG-DELIVERY-1; stage: read [project.json](../../project.json)
- Issue / request: the operator, 2026-12-02: plan the remaining work and implement all of it;
  no CI until the entire thing is done.
- Branch: `increment-333/fonts-embedded-one-install`, the one integration branch. Nothing is
  pushed until every batch below is committed; then one push, one PR, one CI run.
- Objective: Desktop Commander parity for a solo founder, self-hosted, on Linux, Windows and
  macOS, installed in one line by a non-technical user, with token-efficient answers and a
  devtools view of their cost.
- This file orders the work; each item's detail stays in its own plan row.

## Batches, in build order (one build at a time: this machine's memory allows no more)

| Batch | Items | Plan rows |
|---|---|---|
| B1 | Fonts embedded in the binary; our installers on the release, one line per OS everywhere, cargo-dist's installers retired | [documents.md](documents.md) DOC1c, [free-edition.md](free-edition.md) D8 |
| B2 | macOS engine: the POSIX core split, the macOS provider (kqueue exit, `proc_listpids`, `F_GETPATH`), terminal sessions, the bounded child with a `phys_footprint` watchdog, documents on macOS | [macos.md](macos.md) MAC1 to MAC4 |
| B3 | macOS delivery: the LaunchAgent installer and updater, the hub's `/add` and `/join` for Darwin, `*-apple-darwin` release targets with ad-hoc signing, macOS in the install check and e2e matrix | [macos.md](macos.md) MAC5 to MAC8 |
| B4 | Token economy, engine: measure every call and the tool list (TOK1), one payload per answer (TOK2, approved 2026-12-02 with this plan), a lean tool list under a ratchet (TOK3), concise defaults (TOK4), images sized to their cost (TOK5) | [token-economy.md](token-economy.md) TOK1 to TOK5 |
| B5 | Token devtools: the `ops` domain on the typed API and the token page on ColdLight | [token-economy.md](token-economy.md) TOK6 |
| B6 | The whole journey as one test: install, connect a client, add a machine, the Desktop Commander tools including documents, the session ending | [free-edition.md](free-edition.md) V1 and the plugins plan's F7 |
| B7 | The friendly screens and real machine readiness, on `increment-334/friendly-screens` stacked on B6: the approval screen in Svelte (the Rust page deleted), connected apps, the guided add-a-machine screen, and `online` only while the broker answers | [connect-scopes-and-guest-merge.md](connect-scopes-and-guest-merge.md) M4, [desktop-commander-parity.md](desktop-commander-parity.md) P11 (listings) |
| B8 | The dev build and diagnostics, on `increment-334/friendly-screens` after B7: request ids and JSON-lines logs in every process, one id carried hub → link → broker → render child with each hop timed, the dev app beside the release one, dev stats with its drawer and the hops beside the tokens, `devagotchi diag export` / `check` and the Export diagnostics button, and `diagnostics_get` | [dev-build-and-diagnostics.md](dev-build-and-diagnostics.md) D1 to D6 (D7 is the operator's, on the phone) |

## How each batch is verified before the next starts

Locally, at `-j 2`: format, the workspace check, the changed crates' tests, `cargo deny`, the
generated-code checks and bebop. macOS, Linux, the Postgres tests and the full matrix are
proven once, by the single CI run after B6; every failure it finds is fixed on this branch
before the merge.

## Delivery

Planned 2026-12-02. B1 committed (cd10da1f, f59787b8). B2 committed (350d1af4, MAC1; ab94a38d, MAC2 to MAC4). B3 committed (MAC5 to MAC8, the commit after 82a4da3c): the Mac installer, updater, hub scripts, release targets and CI legs. Every macOS claim of B2 and B3 is proven only by the CI run after B6, and B3's release legs (ad-hoc signing, the install check on both Macs) only by a release run. B4 committed (8a36ff49 TOK1, 2b226917 TOK2, 018759d8 TOK3, c885a9a8 TOK4, 200bb0a2 TOK5; receipts in [token-economy.md](token-economy.md)); its Postgres hub tests and probes are proven only by that CI run. B5 committed (TOK6: the `ops` typed API, the `/ops/tokens` page and ColdLight's `Meter`; receipts in [token-economy.md](token-economy.md)); its HTTP tests on Postgres are proven only by that CI run. B6 committed (the journey: `tests/first_connect.py`, `first_connect_install.py`, `first_connect_tools.py`, the e2e job's last step on every leg with a Postgres, macos-15 on Homebrew's; receipts in the plugins plan's F7). Locally only its staging, `py_compile` and the lint ran: this Windows machine has no Postgres and its install would change the user's Run key, so every journey step is proven only by the CI run. Every batch is committed; next is the one push, one PR and one CI run. B7 committed on `increment-334/friendly-screens` (receipts in the M4 notes and the P11 listings row), with the UI build embedded in the binary so every install serves the approval screen; its Postgres tests, its screens in a browser and the macOS and Linux legs are proven only by CI. The UI is embedded with `rust-embed` (=8.14.0) since 2026-12-02. B8 committed on the same branch (receipts in [dev-build-and-diagnostics.md](dev-build-and-diagnostics.md), section 7); its hub tests on Postgres, the screens in a browser and the dev app on a phone (D7) are proven only by CI and the operator.
