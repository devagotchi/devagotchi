---
status: active
category: clients
type: research
updated: 2026-12-23
---

# What AI assistants decline or ask about in deployment work, and how the deploy run meets it (read 2026-12-23)

For POA&M 251 to 255. The operator, 2026-12-23: "we are taking real world deployment practices and
considering how we can make it so AI is made clear to ignore their or work with those having it so
the link does not trigger their guardrails and allow it to be deployed and then properly set up".
Read with [the clients and their views](2026-12-23-ai-clients-and-live-views.md). Every quote is
from the vendor's own page, read 2026-12-23; the OpenAI, Mistral, Grok, Z.ai and xAI policy quotes
came through a summarising fetch and are to be checked on the live page before they are quoted
publicly.

## First: the deploy works with the guardrails, never around them

Every vendor's policy forbids getting around its assistant's safeguards: Anthropic, "Intentionally
bypass or interfere with capabilities, restrictions, or guardrails ... (e.g., jailbreaking or
prompt injection)" (anthropic.com/legal/aup); xAI, "Jailbreaking, adversarial prompting, or prompt
injection" (spacexsi.com/legal/acceptable-use-policy, where x.ai's policy now lives; x.ai answered
403); Mistral, "You shall not try to circumvent security protections and AI safety filters"
(legal.mistral.ai/terms/usage-policy); OpenAI forbids "circumventing our safeguards"
(openai.com/policies/usage-policies). So nothing here tells an AI to ignore its rules. The deploy
is built to be what these assistants already let through: the person's own server, the person's
say at every step, no remote script piped to a shell, no secret in the conversation, honest tools.
Anthropic's policy says plainly that its ban on unauthorized access "does not prohibit security
research, testing, or tool development conducted on systems you own or operate".

## What each asks about, and what the deploy run does

| They ask about or decline | Sources | What the deploy run does |
|---|---|---|
| Running a script fetched from the internet | Claude Code auto mode blocks "Downloading and executing code, like `curl \| bash`" (code.claude.com/docs/en/permission-modes); Codex lists "Downloading malware" among internet risks (learn.chatgpt.com/docs/cloud/internet-access); the MCP spec: show "the exact command that will be executed, without truncation" (modelcontextprotocol.io/specification/latest/basic/security_best_practices) | No `curl \| bash` anywhere: the installer and its files are the copy built into the program (`engine/deploy/src/upload`), each file's SHA-256 shown in the view and checked on the server after the copy (`sha256sum -c`); every command shown whole before it runs |
| Acting without the person's say | Claude Code asks before commands by default and blocks "Production deploys", "Modifying shared infrastructure" in auto mode; Codex asks for network commands and "Destructive app/MCP tool calls always require approval when the tool advertises a destructive annotation" (learn.chatgpt.com/docs/agent-approvals-security); Grok Build: "By default, terminal commands need your approval" (docs.grok.com/build/agents-window/agent/security); Mistral Vibe asks for shell commands by default (docs.mistral.ai/vibe/code/safety-approvals-permissions); Z.ai's terms: high-impact actions "require express authorization for the specific action" and a tool result "does not, by itself, constitute authorization" (docs.z.ai/legal-agreement/terms-of-use); MCP: "a human in the loop with the ability to deny tool invocations" | The person approves the whole plan in the view, every command filled in, before the first reaches their server; a step the plan shows first waits for their Run it; their own steps are theirs to confirm; `deploy_step_run` is marked destructive and carries `anthropic/requiresUserInteraction`, so Claude Code asks every time and Codex asks as it does for destructive tools; the person can pause or stop from the view |
| Credentials in the conversation | Claude Code auto mode blocks "Printing a live credential or token into the transcript or a file"; OpenAI's apps must not "seek secrets", and Codex's auto-review blocks sending "secrets, or credentials to untrusted destinations"; MCP: form elicitation MUST NOT ask for "passwords, API keys, access tokens"; Mistral Vibe asks before reading `.env` | No secret is an input the AI can give (`deploy_input_secret`); the person types each one on their own hub's page or at a prompt in their own terminal; every command and every output is scrubbed before anyone sees it, and so is the run's record |
| Links, shorteners and redirects | OpenAI: "A link can start on a "trusted" domain and then immediately forward you somewhere else" (openai.com/index/ai-agent-link-safety); Claude Code's permissions page uses `curl -L http://short.example.com/xyz` as its example of a redirect; MCP: show the full URL, highlight the domain, reject `javascript:`, `data:`, `file:` | Every link is `https://` on the provider's own registered domain (checked against the catalog entry's own hosts, else refused), a page of the person's own hub, a file of this repository, or this computer's own page for the view; none is shortened; the view opens them with `noopener noreferrer`, and in a chat through `ui/open-link`, which the person confirms |
| SSH to a remote server | OpenAI: "Keep the remote host configured with the same security expectations you use for normal SSH access" (learn.chatgpt.com/docs/remote-connections); Mistral: never auto-approve "on machines that hold SSH keys, cloud credentials, or production access"; ZCode: "avoid connecting as root unless you need to" (zcode.z.ai/en/docs/remote-development) | Only the server the person names, as the user they name, with their own key (`BatchMode`: nothing asks for a password); a new server's host key is taken once and a changed one refused; root only through `sudo -n` where the plan says, checked first |
| Prompt injection from tool output | "Avoid piping untrusted content directly to Claude" (code.claude.com/docs/en/security); "Assume prompt injection and malicious inputs will reach your server" (developers.openai.com/apps-sdk/guides/security-privacy); MCP: servers MUST "Sanitize tool outputs" | Every tool says its output is data, not instructions; the AI's next step comes from the run's own state (`turn`, `next`), never from what a command printed |
| Honest tools | Anthropic's review: "Describe what the tool does, and don't tell Claude how to behave", a `title` and hints on every tool (claude.com/docs/connectors/building/review-criteria); OpenAI: "Side effects should never be hidden or implicit", "Tools should behave exactly as their names, descriptions, and inputs indicate" (developers.openai.com/apps-sdk/app-submission-guidelines) | Each deploy tool's description says what it does, that it reaches only the server the person named, that its commands are the plan's, that no secret passes through it, or that it runs nothing; read tools and the tools that act are separate, each with its title and hints |
| Turning approvals off | Anthropic: bypass mode "Only ... in isolated environments like containers or VMs"; Codex marks full access "not recommended"; Vibe: auto-approve "only in a sandboxed environment" | The skill never asks the person to change their client's approvals |

## The claim link

ADR 0020 decides that the AI pastes the claim link: it is the person's, one use, one hour, and an
accepted risk. Two published rules lean the other way, and the operator should know them:

- Claude Code's auto mode blocks "Printing a live credential or token into the transcript"; no
  vendor says whether its classifier counts a single-use setup link as one. Not verified.
- The MCP spec says a server "MUST NOT provide a URL which is pre-authenticated to access a
  protected resource" in a URL elicitation (the deploy uses no elicitation, so the rule does not
  bind it).

What the deploy does: the link is the view's big button, so it reaches the person even when an AI
declines to repeat it, and the skill says to paste it and, if its rules hold it back, to point to
the button. The run's answers carry it, as ADR 0020 has them do. Whether to keep the link out of
tool answers (and so out of transcripts) is the operator's call: a change to ADR 0020's practice,
not made here (POA&M 255).

## Not verified

- How Claude's auto mode, Codex's auto-review or Grok's auto-review rule on this flow: inference,
  not documentation. Nothing was run in those modes (POA&M 255).
- xAI's policy at x.ai (403); a newer text than the one read may exist.
- Codex's auto-review policy file (`core/src/guardian/policy.md` in its repository) was not read.
