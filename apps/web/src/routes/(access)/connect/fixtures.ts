// The answers the /connect page's stories and tests show, typed against the generated
// `ConnectorsAnswer`: a change to the Rust shape stops these from compiling.

import { ApiError } from "../../../api/call.ts";
import type { ConnectorsAnswer } from "../../../api/generated/client-catalog.ts";

export const answer: ConnectorsAnswer = {
  schema: "devagotchi.connectors-answer/v1",
  mcp_url: "https://hub.test/mcp",
  connectors: [
    {
      id: "claude-code",
      name: "Claude Code",
      vendor: "anthropic",
      surface: "cli",
      remote_mcp: true,
      kind: "cli-command",
      plugin: {
        steps: [
          "/plugin marketplace add devagotchi/devagotchi",
          "/plugin install devagotchi@devagotchi",
          "Hub address, when it asks: https://hub.test",
          "/mcp, choose devagotchi, and sign in",
        ],
      },
      command: "claude mcp add --transport http devagotchi https://hub.test/mcp",
      snippet: null,
      key_snippet: null,
      config_path: null,
      project_config_path: ".mcp.json",
      format: "json",
      steps: [],
      instructions_file: "CLAUDE.md",
      plan_limits: null,
      proof: "docs",
      checked_on: "2026-11-10",
      docs: ["https://code.claude.com/docs/en/mcp"],
      gaps: null,
    },
    {
      id: "cursor",
      name: "Cursor",
      vendor: "anysphere",
      surface: "ide",
      remote_mcp: true,
      kind: "config-file",
      plugin: null,
      command: null,
      snippet: '{\n  "mcpServers": {\n    "devagotchi": { "url": "https://hub.test/mcp" }\n  }\n}',
      key_snippet: null,
      config_path: null,
      project_config_path: ".cursor/mcp.json",
      format: "json",
      steps: ["Settings, Tools and MCP, New MCP Server"],
      instructions_file: null,
      plan_limits: null,
      proof: "ci",
      checked_on: "2026-11-12",
      docs: [],
      gaps: null,
    },
  ],
};

export const refused = new ApiError(
  "hub_unreachable",
  "This hub did not answer.",
  "Check that it is running, then try again.",
  0,
);
