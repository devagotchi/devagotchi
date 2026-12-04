"""Steps 4 and 5 of the solo journey (tests/first_connect.py): Desktop Commander's tools through
the hub on the machine the person just added, then what those calls cost.

The person binds the AI client to an agent and allows its execution on their own pages
(`compose_join_access.register`, as tests/file_access_journey.py does), the AI asks for access to
run commands, interact with them, and read and write files on the machine, and the person
approves each item. Then, all on the machine through the hub: write, read and edit a file; a
search session read to its end; `run`; an interactive operation that waits at a `[y/N]` prompt
(`awaiting_input`) and finishes on the answer typed; a process listed and killed; and the
documents: `write_pdf` then `read_file` on it (its page as text), `write_xlsx`, `edit_xlsx` and
`read_xlsx`, `write_docx`, `edit_docx` and `read_docx`. Last, `get_usage_stats` and the ops
token page's API (`/api/v1/ops/tokens`) must count those calls in bytes and estimated tokens.
"""
import json
import os
import subprocess
import sys
import time
import uuid

from compose_join_access import human, register
from mcp_payload import payload
from operator_browser import call

DOCUMENT_TOOLS = ("write_pdf", "read_file", "write_xlsx", "edit_xlsx", "read_xlsx",
                  "write_docx", "edit_docx", "read_docx")


class Failed(Exception):
    """A step that did not hold: what it was, and the answer that showed it."""


def shown(body) -> str:
    text = body if isinstance(body, str) else json.dumps(body, default=str)
    return text[:4000]


# The failures of checks marked `soft`: the journey went on past them, and fails at its end.
SOFT_FAILURES: list[str] = []


def check(holds, what: str, body=None, soft: bool = False) -> None:
    """PASS `what`, or FAIL with `what` and the failing answer: the journey stops there, or, for
    a `soft` check that later steps do not need, goes on and fails at its end, so one run shows
    every such failure."""
    if not holds:
        if soft:
            SOFT_FAILURES.append(what)
            print(f"FAIL {what} (the journey goes on)\n{shown(body)}", flush=True)
            return
        raise Failed(f"{what}\n{shown(body)}")
    print(f"PASS {what}", flush=True)


class Seat:
    """What compose_join_access's helpers read: the AI's calls and its person's browser."""

    def __init__(self, ai, browser):
        self.ai, self.browser = ai, browser
        self.hub, self.client = ai.hub, ai.client

    @property
    def cookie(self) -> str:
        return self.browser.cookie()

    @property
    def token(self) -> str:
        return self.ai.token

    def tool(self, name: str, arguments: dict | None = None) -> dict:
        return self.ai.tool(name, arguments)


def found(value, key):
    """The first `key` anywhere in `value` (an answer's nesting is not this test's business)."""
    if isinstance(value, dict):
        if key in value:
            return value[key]
        value = list(value.values())
    if isinstance(value, list):
        for item in value:
            hit = found(item, key)
            if hit is not None:
                return hit
    return None


def tools(ai, browser, machine: str) -> None:
    print(f"== 4. Desktop Commander's tools through the hub on {machine}", flush=True)
    seat = Seat(ai, browser)
    # Every tool that takes an idempotency_key (each mutation; an account's file changes
    # require one) gets a fresh one per call, as an AI sends it, so a lost answer can be
    # asked again without doing the work twice.
    keyed = {listed["name"] for listed in ai.mcp("tools/list", {})["tools"]
             if "idempotency_key" in (listed.get("inputSchema") or {}).get("properties", {})}

    def use(tool: str, **arguments) -> dict:
        if tool in keyed:
            arguments.setdefault("idempotency_key", str(uuid.uuid4()))
        result = ai.tool(tool, {"machine": machine, **arguments})
        if result.get("isError"):
            raise Failed(f"{tool} was refused\n{shown(result)}")
        return payload(result)

    try:
        register(seat, machine)
    except AssertionError as refused:
        raise Failed(f"the person binds the client to an agent and allows execution\n{shown(str(refused))}")
    items = [{"capability": capability, "sandbox_level": "unsandboxed", "selector": {}}
             for capability in ("exec", "proc.interactive", "fs.read", "fs.write")]
    requested = ai.tool("request_access", {
        "request_id": "journey-access", "machine": machine, "duration": "1h",
        "selection": {"kind": "items", "items": items},
        "reason": "The solo journey test: files, processes and documents on this disposable machine."})
    check(not requested.get("isError"), "the AI asks for access to run, interact, read and write", requested)
    group = payload(requested)["result"]
    try:
        pending = human(seat, "/api/v1/access-requests?status=pending")["rows"]
        for request in group["request_ids"]:
            item = next(row for row in pending if row["id"] == request)
            human(seat, f"/api/v1/access-requests/{request}/approve",
                  {"version": item["version"], "note": "The journey's own machine."}, key=f"journey-{request}")
    except (AssertionError, StopIteration) as refused:
        raise Failed(f"the person approves each item\n{shown(str(refused))}")
    ready = payload(ai.tool("wait_for_access", {"request_id": group["group_id"], "timeout_s": 0}))
    check(ready.get("status") == "approved", "the person approved each item on their pages", ready)

    # A file: written, read, edited, read back.
    made = use("write_file", path="journey-notes.txt", text="alpha\nbeta\n", mode="create")
    check(made.get("created") is True and len(made.get("sha256", "")) == 64, "write_file creates a file", made)
    read = use("read_file", path="journey-notes.txt")
    check(read.get("text") == "alpha\nbeta\n", "read_file reads it", read)
    edited = use("edit_file", path="journey-notes.txt", old_text="beta", new_text="gamma")
    check(edited.get("replacements") == 1, "edit_file replaces exactly once", edited)
    read = use("read_file", path="journey-notes.txt")
    check(read.get("text") == "alpha\ngamma\n", "the edit reads back", read)

    # A search session, read until it is done.
    started = use("search_start", path=".", pattern="gamma", target="contents")
    hits, offset = list(started.get("matches", [])), started.get("next_offset", 0)
    for _ in range(100):
        more = use("search_read", search_id=started["search_id"], offset=offset)
        hits += more.get("matches", [])
        offset = more.get("next_offset", offset)
        if not more.get("running") and offset == more.get("found", offset):
            break
        time.sleep(0.2)
    listed = use("search_list")
    stopped = use("search_stop", search_id=started["search_id"])
    check(any(str(h.get("path", "")).endswith("journey-notes.txt") for h in hits)
          and any(s.get("search_id") == started["search_id"] for s in listed.get("searches", []))
          and not stopped.get("running"), "a search session finds the line, is listed and stops",
          {"hits": hits, "listed": listed, "stopped": stopped})

    # run: the output and exit code in one answer.
    # Up to 50 s: a first PowerShell in a new profile on Windows starts slowly.
    ran = use("run", command="echo journey-run", wait_seconds=50)
    check(ran.get("exit_code") == 0 and "journey-run" in ran.get("output", ""), "run answers with output and exit code", ran)

    # An interactive operation waits at its prompt, then finishes on the answer typed.
    if os.name == "nt":
        asks = "[Console]::Out.Write('Continue? [y/N] '); $a = [Console]::In.ReadLine(); 'got:' + $a"
    else:
        asks = "printf 'Continue? [y/N] '; read a; echo \"got:$a\""
    started = use("operation_start", idempotency_key=str(uuid.uuid4()), executable="", args=[],
                  command=asks, deadline_ms=120000, interactive={"mode": "pipe"})
    operation = found(started, "operation_id")
    view, waiting = {}, None
    for _ in range(12):
        view = use("operation_wait", operation_id=operation, timeout_ms=10000)
        waiting = found(view, "awaiting_input")
        if waiting:
            break
    check(waiting and "[y/N]" in waiting, "an interactive operation reaches awaiting_input at its prompt", view)
    use("operation_input", operation_id=operation, text="y", keys=["enter"])
    for _ in range(12):
        view = use("operation_wait", operation_id=operation, timeout_ms=10000)
        if view.get("state") not in ("accepted", "running"):
            break
    page = use("operation_read", operation_id=operation, cursor=0, max_bytes=4096)
    output = "".join(frame.get("text", "") for frame in page.get("frames", []))
    check(view.get("state") == "succeeded" and "got:y" in output, "the answer typed reaches it and it finishes",
          {"view": view, "output": output})

    # A process on the machine, listed and killed.
    child = subprocess.Popen([sys.executable, "-c", "import time; time.sleep(120)"],
                             stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        listed = use("list_processes", filter="python", max_results=1000)
        check(any(p.get("pid") == child.pid for p in listed.get("processes", [])), "list_processes shows it",
              listed)
        killed = use("kill_process", pid=child.pid, force=True)
        check(killed.get("pid") == child.pid and killed.get("exited"), "kill_process ends it", killed)
        child.wait(timeout=10)
    finally:
        if child.poll() is None:
            child.kill()
            child.wait(timeout=10)

    # The documents.
    made = use("write_pdf", path="journey.pdf", title="Journey",
               markdown="# Journey\n\nThe whole solo journey, on one page.\n")
    check(made.get("created") and made.get("pages") == 1, "write_pdf makes a one-page PDF", made)
    shown_pdf = use("read_file", path="journey.pdf")
    parts = shown_pdf.get("parts") or [{}]
    text = " ".join((parts[0].get("text") or "").split())
    check(shown_pdf.get("total") == 1 and parts[0].get("as") == "text" and "solo journey" in text,
          "read_file shows the PDF's page as text", shown_pdf)
    book = use("write_xlsx", path="journey.xlsx",
               sheets=[{"name": "Totals", "rows": [["item", "total"], ["a", 2], ["b", "=B2*3"]]}])
    check(book.get("created") and book.get("sheets") == 1, "write_xlsx makes a workbook", book)
    changed = use("edit_xlsx", path="journey.xlsx", range="Totals!B2", rows=[[5]], expected_sha256=book["sha256"])
    check(changed.get("cells") == 1, "edit_xlsx changes one cell", changed)
    cells = use("read_xlsx", path="journey.xlsx", range="Totals!A2:B2")
    check(cells.get("rows") == "a,5", "read_xlsx reads the change", cells)
    word = use("write_docx", path="journey.docx", markdown="# Report\n\nThe journey, in Word.\n")
    check(word.get("created"), "write_docx makes a document", word)
    outline = use("read_docx", path="journey.docx")
    changed = use("edit_docx", path="journey.docx", old_xml=">Report</w:t>", new_xml=">Summary</w:t>",
                  expected_sha256=outline.get("sha256", ""))
    check(changed.get("replacements") == 1, "edit_docx replaces the heading", changed)
    text = use("read_docx", path="journey.docx", mode="text")
    check(str(text.get("lines", "")).startswith("# Summary\n"), "read_docx reads the change", text)


def numbers(ai, browser, url: str) -> None:
    print("== 5. the token numbers", flush=True)
    stats = payload(ai.tool("get_usage_stats"))
    by_tool = {row.get("name"): row for row in stats.get("tools", [])}
    costly = {name: (by_tool.get(name) or {}).get("cost") or {} for name in DOCUMENT_TOOLS}
    check(all(cost.get("answer_bytes", 0) > 0 and cost.get("text_tokens", 0) > 0 for cost in costly.values())
          and (stats.get("cost") or {}).get("text_tokens", 0) > 0
          and (stats.get("tool_list") or {}).get("text_tokens", 0) > 0,
          "get_usage_stats reports bytes and estimated tokens for the document calls and the tool list",
          {"tools": costly, "cost": stats.get("cost"), "tool_list": stats.get("tool_list")})

    status, _, body = call(f"{url}/api/v1/ops/tokens")
    check(status in (401, 403), "the ops tokens API answers no one who is not signed in", body)
    status, _, body = call(f"{url}/api/v1/ops/tokens", headers={"Cookie": browser.cookie()})
    tokens = json.loads(body) if status == 200 else {}
    seen = {row.get("tool"): row.get("cost") or {} for row in tokens.get("tools", [])}
    check(status == 200 and tokens.get("calls", 0) > 0
          and (tokens.get("total") or {}).get("text_tokens", 0) > 0
          and all(seen.get(name, {}).get("text_tokens", 0) > 0 for name in DOCUMENT_TOOLS),
          "/api/v1/ops/tokens shows the signed-in person those calls' bytes and tokens", body)
