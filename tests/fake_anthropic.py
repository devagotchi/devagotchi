"""A stand-in for the Anthropic Messages API, so a real Claude Code calls its tools in a test.

Claude Code takes its model's address from `ANTHROPIC_BASE_URL` (an LLM gateway, in Anthropic's
words). This server is that gateway for one test: each answer is the next step of a script the
test gives it, a tool call or a line of text, so the real `claude` binary does what a model would
have it do (sign in through the plugin's connector, call the hub's tools) with no model and no
key. What each tool answered comes back to it as Claude Code's next request, and is kept here for
the test to check: the tools Claude Code offered (its tool list) and every tool result.

Side requests (a title, a quota check: any request whose tools do not include the script's) are
answered with a short text, as a model would. Nothing here reaches the internet.
"""

import json
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


class Step:
    """One model turn: a tool call (`tool`, `arguments`, where `arguments` may be a function of
    the results so far) or, with no tool, a line of text that ends the turn. `before` runs
    before the turn is answered (the test signing in in the browser while Claude Code waits)."""

    def __init__(self, tool=None, arguments=None, text=None, before=None):
        self.tool, self.arguments, self.text, self.before = tool, arguments, text, before


class Script:
    """The steps of one `claude -p` run, and what came back from each."""

    def __init__(self, prefix: str, steps: list):
        self.prefix = prefix
        self.steps = steps
        self.offered: list[str] = []
        self.results: list[dict] = []
        self.done = threading.Event()
        self.lock = threading.Lock()

    def answer(self, request: dict) -> list:
        """The content blocks for this request: the next step after the tool results it carries."""
        tools = [tool.get("name", "") for tool in request.get("tools") or []]
        if not any(name.startswith(self.prefix) for name in tools):
            return [{"type": "text", "text": "ok"}]
        with self.lock:
            self.offered = tools
            results = tool_results(request.get("messages") or [])
            self.results = results
            index = len(results)
            if index >= len(self.steps):
                self.done.set()
                return [{"type": "text", "text": "Done."}]
            step = self.steps[index]
        if step.before is not None:
            step.before(self)
        if step.tool is None:
            self.done.set()
            return [{"type": "text", "text": step.text or "Done."}]
        arguments = step.arguments(self) if callable(step.arguments) else (step.arguments or {})
        return [{"type": "tool_use", "id": f"toolu_{index:02d}_{int(time.time() * 1000) % 100000}",
                 "name": step.tool, "input": arguments}]

    def result(self, tool: str) -> dict:
        """The last result of `tool` (its full name), or an empty one."""
        for found in reversed(self.results):
            if found["tool"] == tool:
                return found
        return {"tool": tool, "text": "", "is_error": None}


def tool_results(messages: list) -> list:
    """Every tool result in the conversation, in order, with the name of the call it answers."""
    names, out = {}, []
    for message in messages:
        content = message.get("content")
        if not isinstance(content, list):
            continue
        for block in content:
            if block.get("type") == "tool_use":
                names[block.get("id")] = block.get("name")
            elif block.get("type") == "tool_result":
                inner = block.get("content")
                if isinstance(inner, list):
                    text = "\n".join(part.get("text", "") for part in inner if part.get("type") == "text")
                else:
                    text = str(inner or "")
                out.append({"tool": names.get(block.get("tool_use_id"), "?"), "text": text,
                            "is_error": bool(block.get("is_error"))})
    return out


def sse(event: str, data: dict) -> bytes:
    return f"event: {event}\ndata: {json.dumps(data)}\n\n".encode()


def stream(blocks: list, model: str) -> bytes:
    """The answer as Messages API server-sent events."""
    stop = "tool_use" if any(block["type"] == "tool_use" for block in blocks) else "end_turn"
    out = [sse("message_start", {"type": "message_start", "message": {
        "id": "msg_fake", "type": "message", "role": "assistant", "model": model, "content": [],
        "stop_reason": None, "stop_sequence": None, "usage": {"input_tokens": 1, "output_tokens": 1}}})]
    for index, block in enumerate(blocks):
        if block["type"] == "text":
            out.append(sse("content_block_start", {"type": "content_block_start", "index": index,
                                                   "content_block": {"type": "text", "text": ""}}))
            out.append(sse("content_block_delta", {"type": "content_block_delta", "index": index,
                                                   "delta": {"type": "text_delta", "text": block["text"]}}))
        else:
            out.append(sse("content_block_start", {"type": "content_block_start", "index": index,
                                                   "content_block": {"type": "tool_use", "id": block["id"],
                                                                     "name": block["name"], "input": {}}}))
            out.append(sse("content_block_delta", {"type": "content_block_delta", "index": index,
                                                   "delta": {"type": "input_json_delta",
                                                             "partial_json": json.dumps(block["input"])}}))
        out.append(sse("content_block_stop", {"type": "content_block_stop", "index": index}))
    out.append(sse("message_delta", {"type": "message_delta",
                                     "delta": {"stop_reason": stop, "stop_sequence": None},
                                     "usage": {"output_tokens": 1}}))
    out.append(sse("message_stop", {"type": "message_stop"}))
    return b"".join(out)


class QuietServer(ThreadingHTTPServer):
    """A client that hangs up mid-request is not a failure here: no traceback for it."""

    daemon_threads = True

    def handle_error(self, request, client_address):
        import sys
        if not isinstance(sys.exc_info()[1], (ConnectionError, TimeoutError)):
            super().handle_error(request, client_address)


class FakeAnthropic:
    """The server, on a loopback port; `script` is the run being answered."""

    def __init__(self):
        self.script: Script | None = None
        self.paths: list[str] = []
        fake = self

        class Handler(BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"

            def log_message(self, *args):
                pass

            def reply(self, status: int, body: bytes, kind: str) -> None:
                self.send_response(status)
                self.send_header("Content-Type", kind)
                self.send_header("Content-Length", str(len(body)))
                self.end_headers()
                self.wfile.write(body)

            def do_GET(self):
                fake.paths.append("GET " + self.path)
                self.reply(404, b'{"type":"error","error":{"type":"not_found_error","message":"fake"}}',
                           "application/json")

            def do_POST(self):
                length = int(self.headers.get("Content-Length") or 0)
                body = json.loads(self.rfile.read(length) or b"{}")
                path = self.path.split("?")[0]
                fake.paths.append("POST " + path)
                if path.endswith("/count_tokens"):
                    return self.reply(200, b'{"input_tokens": 10}', "application/json")
                if not path.endswith("/v1/messages"):
                    return self.reply(404, b'{"type":"error","error":{"type":"not_found_error","message":"fake"}}',
                                      "application/json")
                script = fake.script
                blocks = script.answer(body) if script else [{"type": "text", "text": "ok"}]
                model = body.get("model", "fake")
                if body.get("stream"):
                    return self.reply(200, stream(blocks, model), "text/event-stream")
                stop = "tool_use" if any(b["type"] == "tool_use" for b in blocks) else "end_turn"
                message = {"id": "msg_fake", "type": "message", "role": "assistant", "model": model,
                           "content": blocks, "stop_reason": stop, "stop_sequence": None,
                           "usage": {"input_tokens": 1, "output_tokens": 1}}
                self.reply(200, json.dumps(message).encode(), "application/json")

        self.server = QuietServer(("127.0.0.1", 0), Handler)
        self.url = f"http://127.0.0.1:{self.server.server_address[1]}"
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def close(self) -> None:
        self.server.shutdown()
