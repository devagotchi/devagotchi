import { describe, expect, it, vi } from "vitest";
import { chat, payload, runIn, runOfPath } from "./deploy.ts";
import { ACT_TOOL, RUN_SCHEMA, WATCH_TOOL, type RunView } from "./generated/deploy.ts";

type Sent = { jsonrpc: string; id?: number; method?: string; params?: Record<string, unknown>; result?: unknown };

/** A chat host as MCP Apps (2026-01-26) has it: the view's parent frame, answering by postMessage. */
function host() {
  const sent: Sent[] = [];
  const listeners: Array<(event: MessageEvent) => void> = [];
  const parent = { postMessage: (message: Sent) => sent.push(message) };
  const win = {
    parent,
    document,
    addEventListener: (_: string, listener: (event: MessageEvent) => void) => listeners.push(listener),
    removeEventListener: () => undefined,
  } as unknown as Window;
  const deliver = (data: unknown) => listeners.forEach((listener) => listener({ source: parent, data } as unknown as MessageEvent));
  const answer = (id: number, result: unknown) => deliver({ jsonrpc: "2.0", id, result });
  return { win, sent, deliver, answer };
}

const run = { schema: RUN_SCHEMA, run: "r1", seq: 4, steps: [], inputs: [], events: [], acts: [] } as unknown as RunView;
const text = (value: unknown) => ({ content: [{ type: "text", text: JSON.stringify(value) }] });

describe("the deploy view in a chat (MCP Apps)", () => {
  it("says hello first, says it is ready after the host answers, and nothing before", async () => {
    const chatHost = host();
    const stop = chat(chatHost.win).start({ run: vi.fn(), live: vi.fn(), lost: vi.fn() });
    expect(chatHost.sent).toHaveLength(1);
    const hello = chatHost.sent[0];
    expect(hello?.method).toBe("ui/initialize");
    expect(hello?.params).toMatchObject({ protocolVersion: "2026-01-26", appInfo: { name: "deploy-view" } });
    chatHost.answer(hello?.id ?? 0, { protocolVersion: "2026-01-26", hostContext: { theme: "dark" } });
    await vi.waitFor(() => expect(chatHost.sent.map((m) => m.method)).toContain("ui/notifications/initialized"));
    expect(document.documentElement.dataset.mode).toBe("dark");
    stop();
  });

  it("draws the run from the tool's result, then follows it with its own watch tool", async () => {
    const chatHost = host();
    const shown = vi.fn();
    chat(chatHost.win).start({ run: shown, live: vi.fn(), lost: vi.fn() });
    chatHost.answer(chatHost.sent[0]?.id ?? 0, {});
    chatHost.deliver({ jsonrpc: "2.0", method: "ui/notifications/tool-result", params: text({ view_url: "http://127.0.0.1:1/deploy/r1?t=x", run }) });
    await vi.waitFor(() => expect(shown).toHaveBeenCalledWith(run));
    await vi.waitFor(() => expect(chatHost.sent.find((m) => m.method === "tools/call")).toBeTruthy());
    const watch = chatHost.sent.find((m) => m.method === "tools/call");
    expect(watch?.params).toMatchObject({ name: WATCH_TOOL, arguments: { run: "r1", after: 4 } });
  });

  it("sends an act through its own act tool and opens a link through the chat", async () => {
    const chatHost = host();
    const transport = chat(chatHost.win);
    transport.start({ run: vi.fn(), live: vi.fn(), lost: vi.fn() });
    const acted = transport.act("r1", "run", "install");
    const call = chatHost.sent.find((m) => m.method === "tools/call");
    expect(call?.params).toEqual({ name: ACT_TOOL, arguments: { run: "r1", action: "run", step: "install" } });
    chatHost.answer(call?.id ?? 0, text(run));
    await expect(acted).resolves.toEqual({ ok: true, run });
    transport.open("https://dash.cloudflare.com/profile/api-tokens");
    expect(chatHost.sent.at(-1)).toMatchObject({ method: "ui/open-link", params: { url: "https://dash.cloudflare.com/profile/api-tokens" } });
  });

  it("answers the host's teardown", () => {
    const chatHost = host();
    chat(chatHost.win).start({ run: vi.fn(), live: vi.fn(), lost: vi.fn() });
    chatHost.deliver({ jsonrpc: "2.0", id: 99, method: "ui/resource-teardown", params: {} });
    expect(chatHost.sent.at(-1)).toEqual({ jsonrpc: "2.0", id: 99, result: {} });
  });
});

describe("reading a deploy tool's answer", () => {
  it("finds the run in each tool's answer, or its id", () => {
    expect(runIn(payload(text(run)))).toEqual({ run });
    expect(runIn(payload(text({ view_url: "u", run })))).toEqual({ run });
    expect(runIn(payload(text({ run: "r1", view_url: "u" })))).toEqual({ id: "r1" });
    expect(runIn(payload({ structuredContent: run }))).toEqual({ run });
    expect(runIn(payload({ content: [{ type: "text", text: "not json" }] }))).toEqual({});
  });

  it("reads the run's id from the page's own address only", () => {
    expect(runOfPath("/deploy/r1a2b3")).toBe("r1a2b3");
    expect(runOfPath("/deploy/r1a2b3/")).toBe("r1a2b3");
    expect(runOfPath("/deploy/../etc")).toBeUndefined();
    expect(runOfPath("/elsewhere/r1")).toBeUndefined();
  });
});
