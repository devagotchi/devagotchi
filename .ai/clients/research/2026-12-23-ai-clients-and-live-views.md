---
status: active
category: clients
type: research
updated: 2026-12-23
---

# Which AI clients can show a live view from an MCP server, and how (read 2026-12-23)

For POA&M 251 to 255: a server's setup driven by any AI, shown live to the operator. The operator,
2026-12-23: "truly ui driven experience where we have the plugin offer the ability to be
transparently showing whatever AI is handling the deployment whether custom/openAI codex/chatgpt
muse ministral, z, claude, grok". Each fact below is from the vendor's own documentation, read on
2026-12-23 (a page read through a summarising fetch: quote it from the page before relying on its
exact words). Check again before building on a fact here: these move. The view built on it:
[ai-operated-deployment](../../deployment/plans/ai-operated-deployment.md), "The deploy view".

## What follows for the design

- **Two ways to show the same view, for every client.** Where the client renders MCP Apps views,
  the view is the resource `ui://devagotchi/deploy` beside the tool's answer. Everywhere else,
  including every terminal client, the AI pastes a one-time link to the same view as a page on the
  operator's own computer (`http://127.0.0.1:<port>/deploy/<run>`). No client gets a feature the
  others lack: the page has every button the chat's view has.
- **The deploy tools are local (stdio) MCP**, because they run SSH from the operator's computer
  through its broker before any hub exists. So a chat that takes only remote MCP servers (claude.ai
  on the web, ChatGPT, grok.com, Le Chat/Vibe Work, Meta AI) cannot drive the deploy itself: its
  AI follows `deploy/SETUP.md` in words, or the deploy reaches it later through a hub's machine
  link (not built; POA&M 255). Every client that runs a local MCP server can drive it: Claude
  Code, Claude Desktop, Codex (CLI, IDE, desktop), VS Code Copilot, Goose, Mistral Vibe Code,
  ZCode, Grok Build, Muse Code.
- **The view's own tools are hidden from models.** The spec says a host MUST NOT give the model a
  tool whose `visibility` lacks `"model"`, and MUST refuse a view's call to a tool whose
  `visibility` lacks `"app"`. A client that renders no view knows nothing of `visibility`, so the
  server lists those tools only to a client that declared the extension, and refuses them to any
  other (its model could press the operator's buttons).
- **Elicitation is not the way in.** Claude's form and URL elicitation work only on MCP revision
  2026-07-28; the others' modes are mostly undocumented. The view carries the operator's
  decisions instead, and no secret passes through it (the operator types each on their own page).
- **Declare-and-read capabilities both ways.** On 2026-07-28 a client declares its extensions in
  each request's `_meta["io.modelcontextprotocol/clientCapabilities"]`, not only at `initialize`.
  The server reads both.

## The clients

| Client | MCP it takes | Renders MCP Apps views | Its own UI instead | Elicitation | Sources |
|---|---|---|---|---|---|
| Claude (claude.ai, Desktop, iOS and Android, Cowork) | Remote: Streamable HTTP (legacy HTTP+SSE "being deprecated"), OAuth or a header or none. Desktop also runs local stdio servers (`claude_desktop_config.json`, MCPB) | **Yes**, "for all users on Claude, Cowork, Claude Desktop, and Claude for iOS/Android": inline; side panel and full screen on web and Desktop, still rolling out, not on mobile | `_meta.ui.preferredDisplayMode` (Claude's own); `ui.domain` = 32 hex of SHA-256(server URL) + `.claudemcpcontent.com` | Form and URL, only on 2026-07-28 ("on 2025-11-25 and earlier, don't rely on forms or links in Claude"); about 90 s per answer | claude.com/docs/connectors/building/index, …/mcp-apps/getting-started, …/mcp-apps/display-modes, …/building/elicitation, …/mcp-apps/external-links; support.claude.com/en/articles/13454812 |
| Claude Code (CLI) | stdio, HTTP, SSE (deprecated), WebSocket; OAuth on HTTP | **No**: `ui://` resources are "pages for a host application to render rather than content for Claude to read", hidden from `@` and the resource list | none | Form (a terminal dialog) and URL (asks to open the browser) | code.claude.com/docs/en/mcp |
| ChatGPT (Apps SDK; Plugins, Add custom MCP server) | Remote only: a public HTTPS endpoint or OpenAI's Secure MCP Tunnel; streamable HTTP (and SSE on the developer-mode page); OAuth, none, or either | **Yes**: "ChatGPT is now fully compatible with the MCP Apps spec" (changelog 2026-02-22): `text/html;profile=mcp-app`, the `ui/*` bridge over postMessage; web, desktop and mobile | `window.openai` for what the spec lacks (checkout, files, modal, widget state); aliases `openai/outputTemplate`, `openai/widgetCSP`, `openai/widgetDomain` | Not documented for the client | developers.openai.com/apps-sdk/mcp-apps-in-chatgpt, /apps-sdk/build/chatgpt-ui, /apps-sdk/reference, /apps-sdk/changelog, /api/docs/guides/developer-mode, /plugins/guides/widget-origin-migration |
| OpenAI Codex (CLI, IDE extension, desktop app) | stdio and streamable HTTP, one `~/.codex/config.toml` for all three; OAuth (`codex mcp login`) | CLI and IDE: **not documented**. Desktop: only implied ("MCP servers configured directly in Codex Desktop use registration-based widget origins") | none documented | `approval_policy.granular.mcp_elicitations` lets prompts surface; modes not stated | learn.chatgpt.com/docs/extend/mcp (`?surface=cli`, `?surface=app`), learn.chatgpt.com/docs/config-file/config-reference |
| VS Code, GitHub Copilot chat | stdio, Streamable HTTP, legacy SSE; OAuth (GitHub, Entra, then CIMD or DCR) | **Yes, experimental**: "inline only (not fullscreen or pip)"; `ui/message` fills the chat input without sending | none | Form and URL, during an active turn | code.visualstudio.com/docs/copilot/guides/mcp-developer-guide, /api/extension-guides/ai/mcp, /docs/copilot/chat/mcp-servers |
| Goose (Desktop 1.19.1 and later) | stdio and Streamable HTTP; OAuth with a loopback callback | **Yes, experimental**, "based on a draft specification": inline or a window of its own; the CLI not documented | MCP-UI (the older way); an Apps extension for standalone windows | Form; URL not stated | goose-docs.ai/docs/guides/interactive-chat/, /docs/tutorials/building-mcp-apps, /docs/guides/mcp-elicitation |
| Mistral Le Chat, now Vibe (Work, Code, Chat) | Vibe Work: custom MCP connectors, admin only, Streamable HTTP, none/Bearer/Basic/OAuth 2.1. Vibe Code CLI: stdio, http, streamable-http | **Not documented**; Work lists resources as unsupported, so a `ui://` read could not work (an inference) | "Mini apps" the agent itself generates in the Canvas | Not documented | docs.mistral.ai/vibe/work/web/connectors/mcp-connectors, /vibe/code/cli/mcp-servers, /vibe/work/web/mini-apps; help.mistral.ai/en/articles/682992 |
| Z.ai (GLM Coding Plan, ZCode) | The plan plugs into ZCode, Claude Code, Codex, Cursor, Cline, Goose and others; ZCode (desktop) hosts stdio and HTTP/SSE servers | **Not documented** for ZCode | none | Not documented | docs.z.ai/devpack/overview, /devpack/tool/zcode, zcode.z.ai/en/docs/mcp-services |
| xAI Grok (grok.com, the API, Grok Build) | grok.com: custom connectors, a public URL. API: Remote MCP Tools, Streaming HTTP and SSE. Grok Build TUI: stdio and remote HTTP. Grok Build Agents Window (desktop): stdio, SSE, Streamable HTTP | **Agents Window: yes** ("Apps (extension)": "Interactive UI views returned by MCP tools"). grok.com, the API and the TUI: not documented | none | Agents Window: supported, modes not stated | docs.grok.com/grok/connectors, /docs/guides/tools/remote-mcp-tools, /build/features/mcp-servers, /build/agents-window/mcp |
| Meta Muse (Muse Code; Meta AI connectors) | Muse Code CLI: stdio and streamable_http, OAuth 2.1 (`muse mcp login`). Meta AI connectors: early access, MCP as one onboarding option | **Not documented** | none | Not documented | dev.meta.ai/docs/muse-code, /docs/muse-code/extending, /products/connectors |
| Any other ("custom"), speaking plain MCP | stdio or HTTP | Only if it declares `io.modelcontextprotocol/ui` | the page link | as it declares | modelcontextprotocol.io/extensions/client-matrix (community list) |

Community lists of hosts that render views (not vendor documentation): the client matrix
(modelcontextprotocol.io/extensions/client-matrix) marks Claude web and Desktop, VS Code Copilot,
Microsoft 365 Copilot, Goose, ChatGPT, Cursor, Glean and Paperclip as full support, and Claude Code
as none; the overview (modelcontextprotocol.io/extensions/apps/overview) names Claude, Claude
Desktop, VS Code Copilot, Microsoft 365 Copilot, Goose, Postman, MCPJam and Archestra.AI.

## The extension, as the view uses it

Stable spec 2026-01-26: github.com/modelcontextprotocol/ext-apps/blob/main/specification/2026-01-26/apps.mdx
(the SDK's `LATEST_PROTOCOL_VERSION` is `"2026-01-26"`; the draft's examples still show an older
one).

- Extension `io.modelcontextprotocol/ui`; a client declares it with
  `capabilities.extensions["io.modelcontextprotocol/ui"] = { "mimeTypes": ["text/html;profile=mcp-app"] }`
  at `initialize`, or on 2026-07-28 in each request's `_meta`.
- A resource is `ui://…` with mimeType `text/html;profile=mcp-app`; its `_meta.ui` holds `csp`
  (`connectDomains`, `resourceDomains`, `frameDomains`, `baseUriDomains`), `permissions`,
  `domain` and `prefersBorder`. An empty `csp` allows no request.
- A tool names its view in `_meta.ui.resourceUri`; `_meta.ui.visibility` is `["model", "app"]`
  by default.
- The view sends `ui/initialize` (`protocolVersion`, `appInfo`, `appCapabilities` with
  `availableDisplayModes`), the host answers (`hostInfo`, `hostCapabilities`, `hostContext`:
  `theme`, `styles`, `displayMode`, `containerDimensions`, `locale`, `timeZone`, `platform`), the
  view sends `ui/notifications/initialized`, and the host sends nothing before it. Then the host
  sends `ui/notifications/tool-input` and `ui/notifications/tool-result` (a `CallToolResult`), and
  may send `ui/notifications/host-context-changed` and `ui/resource-teardown` (with an `id`, a
  `{}` answer awaited).
- The view may ask `tools/call`, `resources/read`, `ui/open-link` (`{url}`; `{}`, or error
  `-32000` when the person or a policy refuses), `ui/message`, `ui/update-model-context` and
  `ui/request-display-mode`, and send `ui/notifications/size-changed`.

## Not verified

- No vendor page read says a chat renders an AI-written Markdown link as clickable, except Claude
  Code (by the terminal). The view's link is pasted as text either way.
- Codex Desktop rendering views is implied, not documented; a community thread reports widgets
  failing there with `resources/read -32603`.
- ChatGPT's client elicitation and `ui/open-link`; Goose's URL elicitation; Mistral's, Z.ai's,
  grok.com's and Meta's view support: none documented.
- Not one of these clients was run against the view here (POA&M 255).
