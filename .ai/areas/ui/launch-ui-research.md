---
status: active
area: ui
kind: research
updated: 2026-12-12
---

# Launch, second wave: the research behind L14, L15 and L17

Gathered 2026-12-12 from public sources; each fact has its source. Read with
[launch-ui.md](launch-ui.md). Check again before building on a fact here: these move.

## Desktop Commander (L17)

- The repository has 10.6k stars and 467 issues: <https://github.com/wonderwhy-er/DesktopCommanderMCP>.
- Remote mode is `npx @wonderwhy-er/desktop-commander@latest remote`, with an OAuth device code
  in the browser, through `https://mcp.desktopcommander.app/mcp`. Clients: ChatGPT, Claude (web,
  desktop, mobile) and Codex. Source:
  <https://raw.githubusercontent.com/wonderwhy-er/DesktopCommanderMCP/main/src/remote-device/README.md>.
- Price: free for 10,000 tool calls a month, or Pro at $20 a month: <https://desktopcommander.app/>.

### Its tools and ours

The tools are from <https://raw.githubusercontent.com/wonderwhy-er/DesktopCommanderMCP/main/README.md>.

| Desktop Commander | Devagotchi |
|---|---|
| get_config, set_config_value | the same |
| start_process, interact_with_process, read_process_output, force_terminate, list_sessions | operation_start, operation_input, operation_read and operation_wait, operation_cancel, operation_list (and `run` for one shot) |
| list_processes, kill_process | the same |
| read_file (files, URLs, Excel, PDF, images) | read_file, read_url, read_xlsx, read_pdf, read_image, read_docx |
| read_multiple_files, write_file, write_pdf | the same; also write_xlsx, write_docx, edit_pdf |
| create_directory, list_directory, move_file, get_file_info | the same, plus file_copy and delete_file |
| start_search, get_more_search_results, stop_search, list_searches | search_start, search_read, search_stop, search_list |
| edit_block | edit_file, edit_xlsx, edit_docx |
| get_usage_stats, get_recent_tool_calls, give_feedback_to_desktop_commander | get_usage_stats, get_recent_tool_calls, give_feedback |
| File Preview UI in Claude Desktop (markdown, images, HTML, a directory browser) | **gap**: the in-chat cards (L14) |
| Remote: list_devices, who_am_i, review_device_call | machines and machines_list, my_grants, approval_request and approval_wait |

### Its users' top complaints, and our answer

The complaints are ranked by reactions and comments:
- by reactions: <https://api.github.com/search/issues?q=repo:wonderwhy-er/DesktopCommanderMCP+is:issue&sort=reactions&order=desc>;
- by comments: the same search with `sort=comments`;
- the top discussions: <https://github.com/wonderwhy-er/DesktopCommanderMCP/discussions?discussions_q=sort%3Atop>.

| Complaint (issue) | Our answer | To prove or build |
|---|---|---|
| Request timeouts, -32001 (#19); Claude keeps polling (#101) | Long jobs are operations that outlive the connection, and `*_wait` tools exist | prove a 10-minute job |
| Configuring allowed paths (#7); denials without actionable detail (#873) | Grants, `my_grants`, `capabilities_list` | each refusal says what to do next |
| Command blocklist bypass (#24); parser false positives and a 5 s PowerShell check (#731, #795, #822, #1061) | Grants and approvals, not a string blocklist | prove PowerShell runs straight away |
| Remote device online but unreachable, disconnects (#661, #811, #798, #331) | The link reconnects; `machine_inspect` and `diagnostics_get` | prove a reconnect |
| Remote auth and session failures, 403 (#622, #738, #871) | One hub sign-in; Claude acts as the person on their own machines (#384) | keep proving it live |
| Telemetry felt like spyware, context pollution (#180, #83) | Measurement is first party and is switched on in Cloud Admin (L16) | say so in the docs |
| Tool descriptions too long (#266) | **Not addressed**: our list is about three times larger | a compact tool profile per client |
| Rollback of changes (#22) | Approvals before risky steps; no undo | a checkpoint before `write_file` and `edit_file` |
| WSL (#10); Windows install (#8) | One line per system from `machine_add` | WSL as its own machine |
| Codebase indexing and fuzzy search (#30, #142) | Search only | later |
| Isolated environments (discussion #38); review before acting (discussion #73) | Devspaces and VMs as machines; `approval_request` | prove it |

## MCP Apps: cards in the chat (L14)

- Specifications:
  - stable, 2026-01-26: <https://github.com/modelcontextprotocol/ext-apps/blob/main/specification/2026-01-26/apps.mdx>;
  - draft (SEP-1865): <https://raw.githubusercontent.com/modelcontextprotocol/ext-apps/main/specification/draft/apps.mdx>.
- Extension `io.modelcontextprotocol/ui`. The resource is `ui://…` with mimeType `text/html;profile=mcp-app`.
- A tool points at its card with `_meta.ui.resourceUri`. The flat `ui/resourceUri` is deprecated. ChatGPT also reads `openai/outputTemplate`:
  <https://developers.openai.com/apps-sdk/mcp-apps-in-chatgpt>.
- The card's messages:
  - the handshake: `ui/initialize`, then `ui/notifications/initialized`;
  - the host sends `tool-input` and `tool-result`;
  - the card may send `tools/call`, `ui/open-link`, `ui/message`, `ui/request-display-mode` and `ui/notifications/size-changed`.
- `_meta.ui.visibility: ["app"]` hides a tool from the model.
  - **We do not use it to decide asks**: a card's call carries the AI client's token, not the person.
  - An ask card opens its `/asks/<id>` page with `ui/open-link`.
- CSP is set with `_meta.ui.csp` (`connectDomains`, `resourceDomains`), and `connect-src` defaults to `'none'`.
  - Claude blocks every outside origin and offers `inline` and `fullscreen` only.
  - Claude's design guidance for cards: <https://claude.com/docs/connectors/building/mcp-apps/design-guidelines>
    - at most 2 actions and 4 to 5 figures on an inline card;
    - no nested scrolling;
    - from 320 px wide.
- Clients, per <https://raw.githubusercontent.com/modelcontextprotocol/modelcontextprotocol/main/docs/extensions/client-matrix.mdx>:
  - Claude web and Desktop, ChatGPT, VS Code and Cursor render cards.
  - Claude Code does not.
  - Claude mobile: the sources disagree.
  - Codex Desktop: only secondary sources say it renders them.
  - Grok and Meta Muse: nothing found.
  - So a card is never the only way: every answer stays in the tool's text too.

### The exact shapes the cards use

These come from the stable spec's text (<https://raw.githubusercontent.com/modelcontextprotocol/ext-apps/main/specification/2026-01-26/apps.mdx>). Everything is JSON-RPC 2.0 over `window.parent.postMessage(…, "*")`.

**What the card sends**
- `ui/initialize`, with `protocolVersion: "2026-01-26"`, `clientInfo` and `appCapabilities`.
  - `availableDisplayModes` goes inside `appCapabilities`.
  - The host answers with `hostContext`: `theme`, `displayMode` and `containerDimensions`.
- `ui/notifications/initialized`. The host sends nothing before it.
- `ui/notifications/size-changed`, with `{width, height}`.
- `ui/open-link`, with `{url}`.
  - The answer is `{}`.
  - An error comes back if the person refused or the URL was invalid.

**What the host sends**
- `ui/notifications/tool-input`, with `{arguments}`.
- `ui/notifications/tool-result`, whose params are the tool's `CallToolResult`.
- `ui/notifications/host-context-changed`, with part of the host context (such as `theme`).

**What the server sets**
- On each resource:
  - `mimeType` is `text/html;profile=mcp-app`;
  - `_meta.ui.csp` can be left out, and the default then allows no requests;
  - `_meta.ui.prefersBorder`.
- On each tool: `_meta.ui.resourceUri`.

## The AI command lines, from their vendors (L15)

**Claude Code** (<https://code.claude.com/docs/en/setup>)

| | Latest | Stable |
|---|---|---|
| macOS, Linux, WSL | `curl -fsSL https://claude.ai/install.sh \| bash` | `curl -fsSL https://claude.ai/install.sh \| bash -s stable` |
| Windows PowerShell | `irm https://claude.ai/install.ps1 \| iex` | `& ([scriptblock]::Create((irm https://claude.ai/install.ps1))) stable` |

- The first `claude` opens a browser to sign in, or `c` copies the link: <https://code.claude.com/docs/en/authentication>.
- The free claude.ai plan does not include Claude Code.

**Codex** (<https://learn.chatgpt.com/docs/codex/cli.md>)

| | Command |
|---|---|
| macOS, Linux | `curl -fsSL https://chatgpt.com/codex/install.sh \| sh` |
| Windows | `powershell -ExecutionPolicy ByPass -c "irm https://chatgpt.com/codex/install.ps1 \| iex"` |
| npm | `npm install -g @openai/codex` |

- Sign in with ChatGPT in the browser, with a `localhost:1455` callback.
- Without a local browser: `codex login --device-auth`, a link and a one-time code, once enabled in ChatGPT's security settings (<https://learn.chatgpt.com/docs/auth>).

Either way, the person opens one link and approves in their own browser. Our ask shows them that
link: we never hold their Claude or ChatGPT sign-in.
