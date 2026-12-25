# Pattern: an integration with a third-party service

How the hub works with a vendor's API (a DNS provider, a mail or text-message API, payments,
telemetry), so that the next one is boring and predictable (the operator, 2026-12-21:
"normalized and boring and predictable and well planned out … a clear layer and UI where it
lets the user watch and learn"). It extends [connectors.md](../../clients/patterns/connectors.md) (an AI client is a
catalog entry) to services the hub calls, and holds platform-foundations D1 and D2
([the plan](../plans/platform-foundations.md)). The shared rules G1 to G14 in
[README.md](../../engine/patterns/shared-rules.md) hold here too.

**Exemplar:** DNS. The entries are `services/ops/providers/catalog/dns/*.json`; the kind's trait and
its adapters are `apps/hub/src/deployment/dns/zone/` (each with its `proof.json`); the act and its steps are
`apps/hub/src/deployment/dns/act/`; the conformance suite and the stand-ins are
`apps/hub/src/deployment/dns/tests/conformance.rs`, `limits.rs` and `stand_in/`.

## The layers

| Layer | Where | Holds |
|---|---|---|
| The entry | `services/ops/providers/catalog/<kind>/<id>.json` | What the vendor is, as data: its credentials, where to get them, its API's base and how a call carries the credentials, the call that proves them, its catches, its sources. |
| The call | `apps/hub/src/ops/providers/vendor/` (`Vendor`) | The one way the hub calls any vendor: the entry's origin only, the credentials as the entry carries them, retries, scrubbing. |
| The adapter | `apps/hub/src/<kind>/<seam>/<vendor>/mod.rs` | What cannot be a field: one vendor's calls, behind its kind's one trait. |
| The act | `apps/hub/src/<kind>/act/` | What the hub does with the trait, whoever's account it is, each step said as it happens and each change on the caller's ledger. |
| Whose it is | `<kind>/service.rs` (the service's own, from Providers) or the connections gateway (a customer's own, tenant-scoped) | The account, the credentials opened from the vault, the audit chain, who may. |
| The screen | `apps/web/src/routes/…` | The answer and its steps, drawn; nothing decided. |

## Rules

1. **The entry is data, and holds the vendor's catches.** One file per vendor per kind
   (`catalog/<kind>/<id>.json`, schema `devagotchi.provider/v1`, generated from
   `services/ops/providers/src/model.rs`). `credentials` are exactly what the adapter needs, each
   `secret` or not, with the vendor's own hint; `get_credentials` is the vendor's page and the
   steps there; `connect.base` is the only origin calls go to; `connect.auth` is how a call
   carries the credentials (`bearer`, `headers`, `basic`, `query`, `body`, `aws-sigv4`);
   `connect.check` is the cheapest call that proves them (a query in its path is split off for
   the origin check), with `expect` when the vendor answers 200 to a refusal. A vendor whose API
   takes an OAuth 2.0 token says `oauth2-token`: its token endpoint's origin and path and its
   grant (`client-credentials`, or `jwt-bearer` with a service account's key), which `Vendor`
   asks before the first call (`providers::vendor::token`). `nameservers` are the host patterns
   of its authoritative nameservers, from its docs: they name it from a domain's NS records
   (`dns::domain`). What an account
   must have before the API works goes in `requirements`, in words the operator reads (GoDaddy's
   one domain or a plan; Namecheap's 20 domains or $50 and its IPv4 whitelist; Porkbun's API
   access per domain). What the docs did not confirm, and what the adapter does about it, goes
   in `verification.gaps`. Every fact carries its page and the date it was read
   (`verification.docs`, `verification.on`); none is filled in from memory.
   `links` are the vendor's pages the operator opens, by link id (`create`, where the credential
   is made; `read`, for an entry with no vendor of its own; or one of its own, GitHub's
   `registry-token`), each with `docs` (the page that documents its URL, or the steps that reach
   it), `read` (the day) and `params` (every query parameter the URL sets, as `docs` gives it: a
   pre-filled form only where the vendor documents one, Cloudflare's token template URL). The
   setup plan names a link by reference (`catalog:<kind>/<id>#<link-id>`, `deploy/setup.json`),
   never by its URL; `link_problems` refuses one off the entry's hosts or setting a parameter it
   does not name (POA&M 247).
2. **One trait per kind, opened with the entry and its credentials alone.** DNS's is
   `dns::zone::Adapter` (find, records, create, overwrite, delete). `zone::open(entry,
   credentials, base)` picks the adapter from the table `ADAPTERS` by the entry's id; nothing in
   an adapter knows whose domain it is. The service's own provider (Cloud Admin › Providers) and
   a customer's own connection (POA&M 97) open the same adapter with their own credentials. An
   entry without an adapter opens as `None`, and its caller says what to do by hand.
3. **Every call through `Vendor::send`.** It goes to the entry's base (or a test's stand-in) and
   only there (`connections::catalog::target`: a path, never a URL; no `..`, `?`, `#`, `@`), on
   a client with a deadline and no redirect. An id or a name a vendor gave goes into a path only
   through `zone::model::segment`. AWS Signature Version 4 is computed in `vendor` and proven by
   AWS's own test vectors.
4. **Errors in the vendor's own words, with what to do next.** An adapter turns a failed answer
   into `Refused` (the credentials, or what they may do: 401, 403, or the vendor's own refusal
   codes, such as Porkbun's `INVALID_API_KEYS_001` at 400 or Namecheap's `1011102` at 200) or
   `Failed`, through `zone::not_done`: the vendor's name, its status, its codes and messages, and
   for a refusal the next step at the vendor (`NEXT`, beside the adapter's id). A vendor's catch
   is said where it is met (Porkbun's API access off, GoDaddy's account not eligible, Namecheap's
   address not whitelisted). An answer that does not read is never taken for an empty one.
5. **No secret anywhere but the call.** Credentials are opened from the vault (`providers`)
   only to make the call; `Vendor` holds them without `Debug`, its errors drop the URL, and
   `Vendor::scrub` takes every secret credential out of a vendor's words before an adapter
   repeats them. No secret in a log, an answer, a refusal, an audit line, a chain event or a
   step; each kind has a test that searches all of them for the credential.
6. **Throttling is tried again, within bounds.** `Vendor::send` sends a throttled call again
   after the vendor's `Retry-After` (at most `MAX_WAIT`), or a short backoff, at most
   `MAX_ATTEMPTS` times; then the vendor's own answer is given back and said as being limited.
   A vendor that throttles with words of its own says so (`Vendor::throttled_when`: Route 53's
   400 `Throttling`, Namecheap's 405). A vendor's limits are in its entry's gaps.
7. **A change is recorded before the next is made, and said as it happens.** The act records
   each change in its caller's ledger (`act::Ledger`: the home tenant's chain for the service's
   own names) before it makes the next; a change refused part-way says what was made before it
   and stops. Every step (finding the zone, reading each host, each change, its audit entry,
   each host left, the read again) is a `DnsStep` in plain words, kept in the answer and sent to
   whoever watches as it is taken (`act::Steps`).
8. **Watched over server-sent events, on the same endpoint.** The act's endpoint asked with
   `Accept: text/event-stream` answers a `step` event per step, then one `done` with the answer
   or one `refused` with the refusal and its status (`dns::http`, as the board's stream serves
   SSE). It is the same call: one input, one permission, one origin check, one audit line per
   change; the act runs on its own task, so a page that leaves does not stop it half way. The
   UI reads it with `apps/web/src/api/stream.ts`, the one other place it may fetch.
9. **A conformance suite per kind, every adapter through it.** One suite of claims, each run
   against every adapter and its stand-in, each failure naming the vendor
   (`dns/tests/conformance.rs`): the zone found, a name's records read and no other's; what is
   missing created, what points elsewhere updated in place, a CNAME (or its equivalent: a
   proxied record, a stray second address) replaced only at a host named; no other record
   touched; a second run changes nothing; a refused credential said in the vendor's words with
   the next step and no secret; a write refused part-way says what was made and changes nothing
   after; a throttled call tried again; every DNS entry has an adapter and a stand-in; each
   entry's check accepts its credentials and no other. A vendor's own catches have their own
   tests (`limits.rs`).
10. **An adapter is released by its proof.** Each adapter folder holds `proof.json`
    (`devagotchi.dns-proof/v1`), and `zone::tried` reads it: a run that passed against the
    vendor's real service (`devagotchi hub dns prove`, run by the operator with their own
    credentials; `tests/dns_live.py` records each run without its words), or the operator's
    release with why. Until then the adapter opens only behind `dns.untried_adapters`. The run
    itself (one TXT record made, read, changed and deleted) is a conformance claim against every
    stand-in.
11. **A stand-in replays the vendor's documented answers.** One file per vendor
    (`dns/tests/stand_in/<vendor>.rs`) over one in-memory zone (`stand_in::Books`), its routes,
    shapes, status codes and refusal codes as the vendor's documentation gives them, the doc
    URLs and the date read at its top; where the docs name a code but not its words, it says so.
    Tests never call a vendor.

## Adding the next one

1. Read the vendor's own API documentation (its reference or OpenAPI file first); write down the
   pages and the date. Do not call the vendor's API.
2. Write or correct its entry: `credentials`, `get_credentials`, `connect` (`base`, `auth`,
   `check` with `expect` if it answers 200 to a refusal), `requirements` (what an account needs),
   `verification` (`docs`, `on`, `gaps`), and `links` (`create` at least, each from the page
   that documents it). Run `cargo test -p devagotchi-providers`.
3. Write its stand-in in `<kind>/tests/stand_in/<vendor>.rs` from those pages, with its `Kit`
   (credentials, the one it checks, its refusal words, its next step, its failure words), and
   add it to `VENDORS`.
4. Write its adapter in `<kind>/<seam>/<vendor>/mod.rs` (its record shapes, pure, in `model.rs`
   when the file would pass 500 lines): a front door naming every endpoint it uses with its URL
   and the date read, `ID`, `NEXT`, an `open(Vendor)`, the trait implemented over `Vendor::send`;
   its `proof.json` with no runs; add its `Entry` to `ADAPTERS`. A vendor that is also a
   registrar gets `services/ops/providers/registrars/<id>.json` (its IANA Registrar IDs, where its
   nameservers are changed).
5. Run the kind's conformance suite and its limits tests until they pass, then the kind's HTTP
   tests on Postgres.
6. Say in the plan (platform-foundations Status) what was read, what passed, and what was not
   run against the real vendor. The operator proves it against a real account
   (`tests/dns_live.py --provider <id> --domain <theirs> --record`) and commits its `proof.json`.

## Anti-patterns

- A `match` on a vendor's id outside `ADAPTERS`; a field added for one vendor when it could be a
  value of an existing one.
- A `reqwest` call in an adapter, a URL built by hand, or a vendor's id in a path unchecked.
- A refusal that says only "failed", or repeats a credential, or a vendor's message passed on
  without `scrub`.
- A stand-in that answers what the adapter wants rather than what the vendor documents.
- A change made with no ledger entry, or reported before it is recorded.

## The checks

| Check | Holds | Lives in |
|---|---|---|
| Every entry reads, sits where its kind and id say, names only its own credentials, dated, over HTTPS | 1 | `services/ops/providers/src/tests/mod.rs` |
| Every DNS entry has an adapter and a stand-in; each entry's check | 2, 9 | `dns/tests/conformance.rs` |
| The conformance claims, for every adapter | 4, 6, 7, 9 | `dns/tests/conformance.rs` |
| Each vendor's catch | 1, 4 | `dns/tests/limits.rs` |
| The origin check, the credentials' places, retries, no secret in an error; AWS's vectors | 3, 5, 6 | `providers/vendor/tests.rs` |
| No credential in any answer, refusal, audit line, event or printout | 5 | `dns/tests/token.rs` |
| Steps streamed, then the answer; refused part-way; same origin and permission | 7, 8 | `dns/tests/stream.rs`; the UI's `apps/web/src/api/stream.test.ts` |
