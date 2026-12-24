// The deploy view's way to its run (ADR 0024 point 3: the UI's only ways to the engine live here).
// One view, two places:
// - in a chat that renders MCP Apps views (io.modelcontextprotocol/ui, spec 2026-01-26), it speaks
//   JSON-RPC 2.0 over postMessage with the chat: ui/initialize, then initialized; the run arrives
//   in the tool's result; it follows the run by calling deploy_run_watch back through the chat,
//   acts with deploy_operator_act, and opens a link with ui/open-link, which the person confirms
//   there. It makes no request of its own (its resource allows none).
// - on its own page on this computer (http://127.0.0.1:<port>/deploy/<run>), it reads the run and
//   its server-sent events from that address, and posts the operator's acts there, and a secret
//   the run asks for, typed in its field, into the operator's vault on this computer. A chat's
//   frame never takes a secret: the value would pass through the chat.

import { ACT_TOOL, GET_TOOL, MAX_WAIT_S, RUN_SCHEMA, WATCH_TOOL, type Act, type RunView } from "./generated/deploy.ts";

/** How a view's caller hears of the run. */
export interface Listener {
  run(run: RunView): void;
  /** The connection to the run went quiet, or came back. */
  live(live: boolean): void;
  lost(message: string): void;
}

/** What an act answered: the run as it now stands, or the engine's refusal. */
export type Acted = { ok: true; run: RunView } | { ok: false; code: string; message: string; next: string };

export interface Transport {
  readonly place: "chat" | "page";
  start(listener: Listener): () => void;
  act(run: string, action: Act, step?: string): Promise<Acted>;
  /** Save a secret the run asks for, by its reference, on this computer: the page's alone. */
  saveSecret(run: string, reference: string, value: string): Promise<Acted>;
  /** Open `url` for the person: through the chat, or in a new tab. */
  open(url: string): void;
}

/** The view's place: a chat's frame, or its own page. */
export function place(window: Window): "chat" | "page" {
  return window.parent !== window ? "chat" : "page";
}

// ---------------------------------------------------------------------------------------------
// In a chat (MCP Apps).

type Rpc = { jsonrpc: "2.0"; id?: number; method?: string; params?: unknown; result?: unknown; error?: { message?: string } };

/** A tool's answer: its structured content, else the JSON of its one text block. */
export function payload(result: unknown): unknown {
  const answer = result as { structuredContent?: unknown; content?: Array<{ type: string; text?: string }>; isError?: boolean } | undefined;
  if (!answer) return null;
  if (answer.structuredContent) return answer.structuredContent;
  const text = answer.content?.find((block) => block.type === "text")?.text;
  if (!text) return null;
  try {
    return JSON.parse(text);
  } catch {
    return null;
  }
}

/** The run in a deploy tool's answer, whichever tool: deploy_run_start's `run`, deploy_run_get's
 *  whole answer, or deploy_view_link's run id (then read). */
export function runIn(value: unknown): { run?: RunView; id?: string } {
  const answer = value as { schema?: string; run?: unknown } | null;
  if (!answer) return {};
  if (answer.schema === RUN_SCHEMA) return { run: answer as RunView };
  if (answer.run && typeof answer.run === "object") return { run: answer.run as RunView };
  if (typeof answer.run === "string") return { id: answer.run };
  return {};
}

export function chat(win: Window = window): Transport {
  const pending = new Map<number, { resolve: (value: unknown) => void; reject: (error: Error) => void }>();
  let next = 1;
  const send = (message: Rpc) => win.parent.postMessage(message, "*");
  const request = (method: string, params: unknown) =>
    new Promise<unknown>((resolve, reject) => {
      const id = next++;
      pending.set(id, { resolve, reject });
      send({ jsonrpc: "2.0", id, method, params });
    });
  const notify = (method: string, params: unknown = {}) => send({ jsonrpc: "2.0", method, params });
  const call = async (name: string, args: Record<string, unknown>) => payload(await request("tools/call", { name, arguments: args }));

  return {
    place: "chat",
    start(listener) {
      let id: string | undefined;
      let seq: number | undefined;
      let stopped = false;
      const shown = (run: RunView) => {
        id = run.run;
        seq = run.seq;
        listener.run(run);
      };
      const follow = async () => {
        while (!stopped && id) {
          try {
            const found = runIn(await call(WATCH_TOOL, { run: id, after: seq ?? 0, wait_seconds: Math.min(25, MAX_WAIT_S) }));
            if (found.run) shown(found.run);
            listener.live(true);
          } catch {
            listener.live(false);
            await new Promise((resolve) => setTimeout(resolve, 3000));
          }
        }
      };
      const handle = async (result: unknown) => {
        const found = runIn(payload(result));
        if (found.run) shown(found.run);
        else if (found.id) {
          const read = runIn(await call(GET_TOOL, { run: found.id }));
          if (read.run) shown(read.run);
        }
        void follow();
      };
      const onmessage = (event: MessageEvent) => {
        if (event.source !== win.parent) return;
        const message = event.data as Rpc;
        if (!message || message.jsonrpc !== "2.0") return;
        if (message.id !== undefined && !message.method && pending.has(message.id)) {
          const waiting = pending.get(message.id);
          pending.delete(message.id);
          if (message.error) waiting?.reject(new Error(message.error.message ?? "refused"));
          else waiting?.resolve(message.result);
          return;
        }
        if (message.method === "ui/notifications/tool-result") void handle(message.params);
        if (message.method === "ui/notifications/host-context-changed") theme(message.params);
        if (message.method === "ui/resource-teardown" && message.id !== undefined) {
          stopped = true;
          send({ jsonrpc: "2.0", id: message.id, result: {} });
        }
      };
      win.addEventListener("message", onmessage);
      const resize = () =>
        notify("ui/notifications/size-changed", {
          width: Math.ceil(win.document.documentElement.scrollWidth),
          height: Math.ceil(win.document.documentElement.scrollHeight),
        });
      const observer = typeof ResizeObserver === "undefined" ? undefined : new ResizeObserver(resize);
      void request("ui/initialize", {
        protocolVersion: "2026-01-26",
        appInfo: { name: "deploy-view", version: "1" },
        appCapabilities: { availableDisplayModes: ["inline", "fullscreen"] },
      })
        .then((answer) => theme((answer as { hostContext?: unknown } | undefined)?.hostContext))
        .catch(() => listener.live(false))
        .finally(() => {
          notify("ui/notifications/initialized");
          observer?.observe(win.document.body);
        });
      return () => {
        stopped = true;
        observer?.disconnect();
        win.removeEventListener("message", onmessage);
      };
    },
    async act(run, action, step) {
      try {
        const found = runIn(await call(ACT_TOOL, { run, action, ...(step ? { step } : {}) }));
        if (found.run) return { ok: true, run: found.run };
        return { ok: false, code: "unavailable", message: "The chat did not hand the run back.", next: "Try again." };
      } catch (error) {
        return { ok: false, code: "refused", message: error instanceof Error ? error.message : String(error), next: "Try again." };
      }
    },
    open(url) {
      void request("ui/open-link", { url }).catch(() => undefined);
    },
    async saveSecret() {
      return {
        ok: false,
        code: "deploy_page_only",
        message: "A secret is never typed in the chat.",
        next: "Type it on this computer's page: ask your AI for its link.",
      };
    },
  };

  function theme(context: unknown) {
    const named = (context as { theme?: unknown } | undefined)?.theme;
    if (named === "light" || named === "dark") win.document.documentElement.dataset.mode = named;
  }
}

// ---------------------------------------------------------------------------------------------
// On its own page.

/** The run's id from the page's address, `/deploy/<run>`. */
export function runOfPath(path: string): string | undefined {
  return /^\/deploy\/([a-z0-9]+)\/?$/.exec(path)?.[1];
}

export function page(win: Window = window): Transport {
  return {
    place: "page",
    start(listener) {
      const id = runOfPath(win.location.pathname);
      if (!id) {
        listener.lost("This page's address names no run.");
        return () => undefined;
      }
      const events = new EventSource(`/deploy/${id}/events`);
      events.addEventListener("run", (event) => {
        listener.run(JSON.parse((event as MessageEvent<string>).data) as RunView);
        listener.live(true);
      });
      events.addEventListener("error", () => listener.live(false));
      void fetch(`/deploy/${id}/state`, { credentials: "same-origin" })
        .then(async (answer) => {
          if (answer.ok) listener.run((await answer.json()) as RunView);
          else listener.lost(answer.status === 403 ? "This page's link was already used, or it expired." : `The run answered ${answer.status}.`);
        })
        .catch((error: unknown) => listener.lost(String(error)));
      return () => events.close();
    },
    async act(run, action, step) {
      const answer = await fetch(`/deploy/${run}/act`, {
        method: "POST",
        credentials: "same-origin",
        headers: { "content-type": "application/json" },
        body: JSON.stringify(step ? { action, step } : { action }),
      });
      const body = (await answer.json()) as RunView | { error: { code: string; message: string; next: string } };
      if ("error" in body) return { ok: false, ...body.error };
      return { ok: true, run: body };
    },
    async saveSecret(run, reference, value) {
      const answer = await fetch(`/deploy/${run}/secret`, {
        method: "POST",
        credentials: "same-origin",
        headers: { "content-type": "application/json" },
        body: JSON.stringify({ reference, value }),
      });
      const body = (await answer.json()) as RunView | { error: { code: string; message: string; next: string } };
      if ("error" in body) return { ok: false, ...body.error };
      return { ok: true, run: body };
    },
    open(url) {
      win.open(url, "_blank", "noopener,noreferrer");
    },
  };
}
