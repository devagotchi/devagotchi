// The card's side of MCP Apps (io.modelcontextprotocol/ui, spec 2026-01-26): JSON-RPC 2.0 over
// postMessage with the chat that shows it. It says hello (ui/initialize, then initialized), draws
// each tool result it is sent, follows the chat's light or dark theme, says how tall it is, and
// asks the chat to open a link (ui/open-link), which the person confirms there. Nothing else:
// the card makes no request of its own (its CSP allows none).
(() => {
  const pending = new Map();
  let next = 1;
  const send = (message) => window.parent.postMessage(message, "*");
  const request = (method, params) =>
    new Promise((resolve, reject) => {
      const id = next++;
      pending.set(id, { resolve, reject });
      send({ jsonrpc: "2.0", id, method, params });
    });
  const notify = (method, params) => send({ jsonrpc: "2.0", method, params: params || {} });
  const handlers = {};
  window.addEventListener("message", (event) => {
    if (event.source !== window.parent) return;
    const message = event.data;
    if (!message || message.jsonrpc !== "2.0") return;
    if (message.id !== undefined && !message.method && pending.has(message.id)) {
      const waiting = pending.get(message.id);
      pending.delete(message.id);
      if (message.error) waiting.reject(message.error);
      else waiting.resolve(message.result);
      return;
    }
    const handle = message.method && handlers[message.method];
    if (handle) handle(message.params || {});
  });
  // What a tool answered: its structured content, else the JSON in its text.
  const payload = (result) => {
    if (!result) return null;
    if (result.structuredContent) return result.structuredContent;
    const text = (result.content || []).find((block) => block.type === "text");
    try {
      return text ? JSON.parse(text.text) : null;
    } catch {
      return null;
    }
  };
  const theme = (context) => {
    if (context && (context.theme === "light" || context.theme === "dark")) document.documentElement.dataset.theme = context.theme;
  };
  const resize = () =>
    notify("ui/notifications/size-changed", {
      width: Math.ceil(document.documentElement.scrollWidth),
      height: Math.ceil(document.documentElement.scrollHeight),
    });
  // A small element with words, never markup: names and outputs are the person's data.
  const el = (tag, className, text) => {
    const made = document.createElement(tag);
    if (className) made.className = className;
    if (text !== undefined && text !== null) made.textContent = String(text);
    return made;
  };
  const still = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  // A number counting up to `to`, or set at once when the person asked for less motion.
  const count = (node, to) => {
    if (still || !window.requestAnimationFrame) {
      node.textContent = to.toLocaleString();
      return;
    }
    const start = performance.now();
    const step = (now) => {
      const t = Math.min(1, (now - start) / 600);
      node.textContent = Math.round(to * (1 - Math.pow(1 - t, 3))).toLocaleString();
      if (t < 1) requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  };
  window.card = {
    el,
    count,
    payload,
    open(url) {
      return request("ui/open-link", { url }).catch(() => {});
    },
    async start(draw) {
      handlers["ui/notifications/tool-result"] = (result) => {
        draw(payload(result));
        resize();
      };
      handlers["ui/notifications/host-context-changed"] = theme;
      try {
        const answer = await request("ui/initialize", {
          protocolVersion: "2026-01-26",
          clientInfo: { name: "hub-card", version: "1" },
          capabilities: {},
          appCapabilities: { availableDisplayModes: ["inline"] },
        });
        theme(answer && answer.hostContext);
      } catch {
        // A chat that does not answer still gets the card drawn when a result arrives.
      }
      notify("ui/notifications/initialized", {});
      if (window.ResizeObserver) new ResizeObserver(resize).observe(document.body);
    },
  };
})();
