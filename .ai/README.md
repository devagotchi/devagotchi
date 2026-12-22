# ALPHA = PRE-RELEASE. NOTHING IS IN PRODUCTION.

**The toggle is `"stage"` in [project.json](project.json). `alpha` means pre-release.** Read it
before anything else. It stays `alpha` until the operator promotes it ([how](process/lifecycle.md)).

While it says `alpha`, every agent on every task works like this:

- **Nothing is live.** There are no production users, deployments or data to protect.
- **When something fails, leave it failed and work it all the way through.** No rollback, no
  retreat, no stopping to report it. Find the cause and fix forward until it works.
- **No production thinking.** No rollback plans, staged rollouts, release gates, compatibility
  layers, migration paths or "not safe to deploy" verdicts. They arrive with promotion.
- **Do not stop to ask whether to continue.** Keep going until the work is done.
- **Do not burn CI** on work you know is incomplete. Test the smallest relevant slice.

Alpha never excuses: broken authorization, tenant boundaries or secret handling, lost user data,
hidden failures, or claiming something works when it was not run.

---

# AI development contracts

Root [AGENTS.md](../AGENTS.md) is the instruction entry point; this directory supplies
its versioned contracts, not another agent or task engine.

| Canonical identifier | Owner |
|---|---|
| DG-LIFECYCLE-1 | [Lifecycle and explicit production promotion](process/lifecycle.md); [machine state](project.json) |
| DG-DELIVERY-1 | [Planning, validation, autonomy and delivery](process/workflow.md) |
| DG-CAPTURE-1 | [Consent, local journal, evidence and dataset eligibility](process/capture.md) |
| DG-ADAPTER-1 | [Harness-specific adapters and capability limits](process/adapters.md) |
| DG-RETRY-1 | [The broker's retry lifecycle: permanent retired keys, retry identity, refusal and history size](process/retry-lifecycle.md) |

- **[Operator rules](operator-rules.md): the operator's own instructions. They hold over every
  other file here, this index and `AGENTS.md` included. Read them first.**
- [What is being built](../docs/product.md): the one product description; every other document
  agrees with it. [Lexicon](lexicon.yaml): the words used here.

## Where everything lives ([ADR 0009](decisions/0009-plans-decisions-and-agent-context-live-in-ai-by-area.md))

| What | Where | Rule |
|---|---|---|
| The work order | [poam.md](poam.md) | Only its active sprint is worked; an item closes with its evidence. |
| Decisions | [decisions/](decisions/) | `NNNN-<what-was-decided>.md`; never edited once accepted, only superseded. |
| Plans and research | `areas/<area>/<slug>.md` | One area per code boundary; front matter says its status. |
| What is done or replaced | `archive/<area>/` | Kept with its history; read only when a live document points there. |
| How work flows | [process/](process/) | Lifecycle, delivery, capture, adapters, the plan template. |
| How code is written | [patterns/](patterns/README.md) | Reusable guidance, not decisions. |
| What is enforced | [rules/](rules/) | One folder per rule, checked by [bebop](../devtool/bebop/README.md). |

**Working on code?** Find its area below and read the card first: it lists every live plan and
decision for that code. Change a plan in the same commit as the code it describes; a new plan goes
in its area with front matter (copy [the template](process/plan-template.md)), never beside it.

<!-- bebop:generated begin: the areas, from .ai/areas; do not edit by hand -->

- [`deploy`](areas/deploy/README.md): Deploying a hub
- [`devtool`](areas/devtool/README.md): Devtools: bebop and the authoring framework
- [`hub-agenticff`](areas/hub-agenticff/README.md): AgenticFF in the hub: boards, tickets, approvals
- [`hub-client-catalog`](areas/hub-client-catalog/README.md): AI clients and the plugins
- [`hub-connections`](areas/hub-connections/README.md): Connections to outside services
- [`hub-events`](areas/hub-events/README.md): Sessions and the event stream
- [`hub-hosts`](areas/hub-hosts/README.md): Hosts: the service's names and the paths of its parts
- [`hub-identity`](areas/hub-identity/README.md): Identity: accounts, sign-in, sessions
- [`hub-knowledge`](areas/hub-knowledge/README.md): Knowledge: terms and factoids
- [`hub-providers`](areas/hub-providers/README.md): Providers, roles and platform foundations
- [`hub-tenancy`](areas/hub-tenancy/README.md): Tenancy: the hosted service, plans, billing
- [`machine-engine`](areas/machine-engine/README.md): The machine engine (Desktop Commander parity)
- [`product`](areas/product/README.md): The product: editions, launch, roadmap
- [`ui`](areas/ui/README.md): The UI: ColdLight, the shell, the console

<!-- bebop:generated end -->

Raw chats, journals and evidence live outside the checkout in the operator's private state
directory. Repository hook configs capture nothing until the operator opts in.
