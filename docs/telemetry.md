Once a day this hub sends Devagotchi a small report: counts of the tools called and how they ended, the AI apps and plugin versions that called them, how many machines and boards it has, the build and its channel, and the operating systems and processors of the hub and its machines. Never a command, path, file content, name, email or address. Each report carries this install's random id, made when it first started and tied to nothing else, so installs can be counted; never who runs it. Its owner can replace that id with a new one at any time on /admin/telemetry. It is how the free edition is paid for: it shows us what to fix first, and the more hubs send, the better the free limits and features we can offer.

A deploy turns it off with DEVAGOTCHI_TELEMETRY=off (or "telemetry": {"enabled": false} in the hub's config file); docs/telemetry.md says how.

The two paragraphs above are the words the hub prints when it starts and shows on
`/admin/telemetry`; a test keeps them the same here.

## Who sends, and when

- **Only the hub sends.** Your machines' brokers, their links and the MCP adapter make no
  request of their own; the build refuses HTTP client libraries in them (`deny.toml`). The
  Devagotchi plugin in your AI app sends nothing either: it says its version on its own
  connection to your hub, and the hub counts it.
- **Nothing in the first day.** The first report is sent no sooner than 24 hours after the hub
  first starts, so you can read it on `/admin/telemetry` before it leaves.
- **Nothing at install, at start, or when you turn it off.** No install ping, no event stream,
  no per-call send, and no message to say telemetry was turned off.
- **One report a day,** for the UTC day before, sent from an hourly pass. A report the receiver
  does not take is tried again each hour for up to 7 days, then marked too old and never sent.
- **Not from a development build or CI.** A hub built from source without a release name, or
  running with `CI` set, sends nothing.

## Exactly what a report holds

Every field, and nothing else: the receiver refuses a report with any other field, and a
test fails if one is added without being listed here. A report is version 2
(`docs/telemetry/v2.schema.json`); its first ten fields are the envelope every record the hub
emits carries ([measurement.md](../.ai/ops/patterns/measurement.md), "The envelope").

| Field | What it is |
|---|---|
| `schema` | The report's contract and version, `devagotchi.telemetry/2`. |
| `id` | 32 random hex characters, made for this report alone. |
| `source` | `telemetry`. |
| `kind` | `report.daily`. |
| `at_ms` | When the report was made, in milliseconds since 1970 (UTC). |
| `hub` | This install's id: 32 random hex characters, made when the hub first started and tied to nothing else (no name, address, hardware or account goes into it). The same on each of its reports, so installs can be counted and how long they run, until its owner replaces it on `/admin/telemetry`; reports already made keep the one they carry. |
| `edition` | `self_hosted` or `hosted`. |
| `build` | Its build (`main-9e38f47`, `0.2.0`). |
| `channel` | Where the build comes from: `release`, `main`, `ci` or `dev`. |
| `day` | The UTC day it counts, `YYYY-MM-DD`. |
| `host` | The machine the hub runs on: |
| `host.os` | `linux`, `macos`, `windows` or `other`. |
| `host.arch` | `x86_64`, `aarch64` or `other`. |
| `host.age_days` | How long since it first started, in buckets: `0-1`, `2-7`, `8-30`, `31-90`, `91-365`, `366+`. Never a date. |
| `accounts` | How many accounts made at least one call that day. Never which. |
| `machines` | Machines added and not removed, counted by platform (`linux-x86_64`, `windows-aarch64`, or `unknown`). Never their names. |
| `boards` | How many boards the hub holds. Never whose or which. |
| `clients` | Calls counted by the family of AI app that made them: `claude`, `chatgpt`, `grok`, `cursor`, `other`, or `none`. |
| `plugins` | Calls counted by the Devagotchi plugin's version, for calls that came through it. |
| `calls` | The day's calls, each row a tool and an outcome with its count: |
| `calls.tool` | The tool's name, as the hub declares it (`read_file`), or `other`. |
| `calls.outcome` | `ok`, an error code (`broker_offline`), or `other`. |
| `calls.count` | How many. |
| `errors` | The calls that were refused or failed, counted by their code (`not_granted`: 3). |

What a report never holds: a command or its arguments, a path, a file's content, a search,
a URL, a name of a person, account, machine or project, an email, an IP address, a hostname,
a token, or anything a person or their AI typed. A tool name or outcome that is not one the
hub declares is counted as `other`, so nothing typed can reach a report.

## Where it goes

To `https://devagotchi.com/api/v1/telemetry/reports`, the project's own hub (the hosted service,
which receives on every name it answers, its site's included), unless the deploy says otherwise.
The address is the site's `links.telemetry`
(`engine/hub/site/default/site.json`); `telemetry.endpoint` or `DEVAGOTCHI_TELEMETRY_ENDPOINT`
replaces it. That hub keeps each report by its `id`, with the install it came from, and never
reads the sender's address into what it keeps; it holds the address in memory for at most an
hour, only to limit how many reports one address may send. Its staff read the installs, added
up, in Cloud Admin › Installation › Installs: how many, on which build, channel, operating
system and processor, active in the last day, week and month, and each install by the first
8 characters of its random id.

## Seeing it

`/admin/telemetry`, for the hub's owner, shows:

- whether telemetry is on, and if not why (turned off, a development build, CI);
- this install's id in full: "This hub's install id is random, made when it first started; it is
  tied to no name, address, hardware or account, and every report carries it so installs can be
  counted. Make a new one at any time: the reports already made keep the one they carry." Its
  *Make a new install id* step, confirmed on the page itself, replaces it with a new random one
  for every report and signal made after (`ops_telemetry_install_reset` for the same, by whoever
  holds `settings:manage`; each reset on the hub's audit chain). The project then counts the hub
  as a new install;
- today's report so far, exactly as it would be sent if the day ended now, but for its id;
- every report made, each with what was sent, when, where, and what the receiver answered.

## Turning it off

Telemetry is part of the free edition, and a deploy can still turn it off. Set it where the
hub's other settings are set at deploy, then restart the hub:

| How the hub runs | What to set | Then |
|---|---|---|
| Docker Compose (`deploy/compose/install.sh`) | `DEVAGOTCHI_TELEMETRY=off` in the stack's `.env`; `install.sh` keeps it when run again | `docker compose up -d` |
| `install-devagotchi.sh --hub` (a systemd user service) | `"telemetry": {"enabled": false}` in the hub account's `~/.config/devagotchi/hub.json`; the installer keeps the file | `systemctl --user restart devagotchi-hub` |
| Anything else | `DEVAGOTCHI_TELEMETRY=off` in the hub's environment | restart the hub |

Off, the hub makes no report, keeps no count, deletes the reports still waiting, and sends
nothing. Nothing else changes: no feature, limit or speed depends on it.

| Setting | Variable | Default |
|---|---|---|
| `telemetry.enabled` | `DEVAGOTCHI_TELEMETRY` (`on`, `off`) | on |
| `telemetry.endpoint` | `DEVAGOTCHI_TELEMETRY_ENDPOINT` | the site's `links.telemetry`: the project's hub |
| `telemetry.receive` | `DEVAGOTCHI_TELEMETRY_RECEIVE` (`on`, `off`) | off: only the project's hub takes reports |

## Still open

- The licence: the FSL says nothing about telemetry yet. Wording that makes it part of free
  use is for counsel.
- Whether the data above is anonymous for GDPR purposes: designed to be (an install's id is
  random and tied to nothing else, no address is kept, counts and codes only), and for counsel
  to confirm. Version 2 added the install's id (it is pseudonymous: reports of one install can
  be joined to each other, never to a person); version 1 had none.
