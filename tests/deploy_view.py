#!/usr/bin/env python3
"""A server set up through `devagotchi mcp --deploy` by a plain MCP client, its operator acting on
the run's page, while a browser shows the page at each stage.

    python tests/deploy_view.py --devagotchi target/debug/devagotchi [--home DIR] [--shots DIR]
                                [--until claim] [--target-port 2222] [--hub-port 18787]

It starts a server to deploy to (tests/fixtures/deploy_target: Debian with SSH, a `deploy` user
with passwordless sudo and Docker inside, `docker run --privileged`), gives it a fresh key, and
points every deploy command at it through an SSH configuration file of the test's own
(DEVAGOTCHI_DEPLOY_SSH_CONFIG). The plan is the one this build carries (deploy/setup.json) with
one change, said in the run as its source (DEVAGOTCHI_DEPLOY_PLAN): the self-hosted install line
adds `--edge external --no-timer --hub-bind 0.0.0.0 --public-url http://127.0.0.1:<hub-port> --rp-id 127.0.0.1`, as
CI's tests/deploy_scripts.sh installs, since the container has neither systemd nor ports 80 and 443
of its own.

The client is the AI: it calls only the deploy tools, never names a command, and never sees a
secret (it is checked). The operator is this script too, on the run's page over HTTP with the
link's session (confirm the answers, approve the plan, press Run it, skip what is optional). With
--shots, Chromium (Playwright) opens the same page at 390 and 1280 px and screenshots each stage.
Each step prints PASS or FAIL; the first failure exits 1.
"""
import argparse
import http.cookiejar
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
parser = argparse.ArgumentParser()
parser.add_argument("--devagotchi", required=True)
parser.add_argument("--home", default=None, help="a folder for this run's state, keys and record (default: a fresh temporary one)")
parser.add_argument("--shots", default=None, help="screenshot each stage into this folder (Playwright's Chromium)")
parser.add_argument("--until", default="claim", help="stop when the run reaches this step (default claim: the link is the operator's)")
parser.add_argument("--target-port", type=int, default=2222)
parser.add_argument("--hub-port", type=int, default=18787)
parser.add_argument("--keep", action="store_true", help="leave the target container running")
args = parser.parse_args()

home = pathlib.Path(args.home or tempfile.mkdtemp(prefix="deploy-view-")).resolve()
home.mkdir(parents=True, exist_ok=True)
transcript = (home / "transcript.jsonl").open("w", encoding="utf-8")
started = time.time()


def say(ok, what, detail=""):
    print(("PASS " if ok else "FAIL ") + what + (f": {detail}" if detail else ""), flush=True)
    if not ok:
        if "stop_broker" in globals():
            stop_broker()
        if "container" in globals() and not args.keep:
            subprocess.run(["docker", "rm", "-f", container], capture_output=True)
        raise SystemExit(1)


# ---- the server to deploy to -------------------------------------------------------------------
ssh_dir = home / "ssh"
ssh_dir.mkdir(exist_ok=True)
key = ssh_dir / "key"
if not key.exists():
    subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-f", str(key)], check=True)
if os.name == "nt":
    # Windows' OpenSSH refuses a key others may read: this user alone.
    subprocess.run(["icacls", str(key), "/inheritance:r", "/grant:r", f"{os.environ['USERNAME']}:F"], check=True, capture_output=True)
known = ssh_dir / "known_hosts"
config = ssh_dir / "config"
config.write_text(
    "Host deploy-target\n"
    "  HostName 127.0.0.1\n"
    f"  Port {args.target_port}\n"
    f"  IdentityFile {key.as_posix()}\n"
    "  IdentitiesOnly yes\n"
    f"  UserKnownHostsFile {known.as_posix()}\n",
    encoding="utf-8",
)
container = f"dvg-deploy-target-{os.getpid()}"
subprocess.run(["docker", "rm", "-f", container], capture_output=True)
run = subprocess.run(
    # Docker inside keeps its images on a volume: overlayfs on the container's own overlay cannot
    # convert an image layer's whiteouts.
    ["docker", "run", "-d", "--privileged", "--name", container, "-v", "/var/lib/docker",
     "-p", f"127.0.0.1:{args.target_port}:22", "-p", f"127.0.0.1:{args.hub_port}:8787",
     "-e", "AUTHORIZED_KEY=" + (key.with_suffix(".pub")).read_text().strip(), "dvg-deploy-target:test"],
    capture_output=True, text=True)
say(run.returncode == 0, "the server to deploy to is up", run.stderr.strip() or container)

# ---- the plan: this build's, with the install line CI's deploy test uses ----------------------
plan = json.loads((ROOT / "deploy" / "setup.json").read_text(encoding="utf-8"))
for step in plan["steps"]:
    if step["id"] == "install":
        line = step["run"]["self-hosted"]
        step["run"]["self-hosted"] = line + f" --edge external --no-timer --hub-bind 0.0.0.0 --public-url http://127.0.0.1:{args.hub_port} --rp-id 127.0.0.1"
plan_file = home / "plan.json"
plan_file.write_text(json.dumps(plan, indent=2), encoding="utf-8")

# ---- the AI: a plain MCP client on `devagotchi mcp --deploy` -----------------------------------
env = dict(os.environ)
env.update({
    "DEVAGOTCHI_STATE_DIR": str(home / "state"),
    "DEVAGOTCHI_CONFIG_DIR": str(home / "config"),
    # The broker's config of this run's own, never the machine's (an environment may name one).
    "DEVAGOTCHI_BROKER_CONFIG": str(home / "config" / "broker.json"),
    "DEVAGOTCHI_DEPLOY_PLAN": str(plan_file),
    "DEVAGOTCHI_DEPLOY_SSH_CONFIG": config.as_posix(),
})
if os.name == "nt":
    # The system's OpenSSH (it reads Windows paths), ahead of any other ssh on PATH.
    env["PATH"] = r"C:\Windows\System32\OpenSSH;" + env["PATH"]


def stop_broker():
    """Stop the broker `devagotchi mcp --deploy` started in this run's state folder, and only it."""
    state_dir = str(home / "state")
    if os.name == "nt":
        script = ("Get-CimInstance Win32_Process -Filter \"Name='devagotchi.exe'\" | "
                  f"Where-Object {{ $_.CommandLine -like '*{state_dir}*' }} | "
                  "ForEach-Object { Stop-Process -Id $_.ProcessId -Force }")
        subprocess.run(["powershell", "-NoProfile", "-Command", script], capture_output=True)
    else:
        subprocess.run(["pkill", "-f", f"devagotchi start --state-dir {state_dir}"], capture_output=True)


class Client:
    def __init__(self, ui=False):
        self.proc = subprocess.Popen([args.devagotchi, "mcp", "--deploy"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     stderr=open(home / "adapter.log", "a", encoding="utf-8"), text=True, encoding="utf-8",
                                     bufsize=1, env=env)
        self.id = 0
        capabilities = {}
        if ui:
            capabilities["extensions"] = {"io.modelcontextprotocol/ui": {"mimeTypes": ["text/html;profile=mcp-app"]}}
        self.info = self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": capabilities,
                                            "clientInfo": {"name": "deploy-view-test", "title": "The test client", "version": "1"}})
        self.rpc("notifications/initialized", notify=True)

    def rpc(self, method, params=None, notify=False):
        message = {"jsonrpc": "2.0", "method": method}
        if params is not None:
            message["params"] = params
        if not notify:
            self.id += 1
            message["id"] = self.id
        self.proc.stdin.write(json.dumps(message) + "\n")
        self.proc.stdin.flush()
        if notify:
            return None
        while True:
            line = self.proc.stdout.readline()
            if not line:
                raise SystemExit("the adapter closed; see " + str(home / "adapter.log"))
            reply = json.loads(line)
            if reply.get("id") == self.id:
                return reply

    def call(self, tool, arguments, refused=None):
        """A tool's answer as JSON; `refused`, the code it must refuse with instead."""
        reply = self.rpc("tools/call", {"name": tool, "arguments": arguments})
        transcript.write(json.dumps({"at": round(time.time() - started, 1), "tool": tool, "arguments": arguments, "reply": reply}) + "\n")
        transcript.flush()
        result = reply.get("result", {})
        text = next((b["text"] for b in result.get("content", []) if b.get("type") == "text"), "{}")
        answer = json.loads(text)
        if refused is not None:
            say(result.get("isError") and answer.get("code") == refused, f"{tool} refuses with {refused}", answer.get("message", ""))
            return answer
        if result.get("isError"):
            say(False, f"{tool} answered", json.dumps(answer))
        return answer

    def close(self):
        self.proc.stdin.close()
        self.proc.wait(timeout=30)


# A client that renders views gets the view's own tools, marked for the view alone.
viewer = Client(ui=True)
listed = viewer.rpc("tools/list")["result"]["tools"]
own = [t for t in listed if t["name"] in ("deploy_run_watch", "deploy_operator_act")]
say(len(own) == 2 and all(t["_meta"]["ui"]["visibility"] == ["app"] for t in own),
    "a client that renders views lists the view's own tools, visibility app")
viewer.close()

ai = Client()
tools = ai.rpc("tools/list")["result"]["tools"]
names = sorted(t["name"] for t in tools)
say("deploy_operator_act" not in names and "deploy_run_watch" not in names,
    "a plain MCP client is not given the operator's buttons", ", ".join(names))
say(all("command" not in json.dumps(t["inputSchema"].get("properties", {})) for t in tools),
    "no deploy tool takes a command from the AI")
start_tool = next(t for t in tools if t["name"] == "deploy_run_start")
say(start_tool["_meta"]["ui"]["resourceUri"] == "ui://devagotchi/deploy", "deploy_run_start names the view")
resources = ai.rpc("resources/list")["result"]["resources"]
say(any(r["uri"] == "ui://devagotchi/deploy" and r["mimeType"] == "text/html;profile=mcp-app" for r in resources),
    "the view is an MCP Apps resource")
read = ai.rpc("resources/read", {"uri": "ui://devagotchi/deploy"})
html = read.get("result", {}).get("contents", [{}])[0].get("text", "")
say("<script" in html and "ui/initialize" in html, "the resource is the built view, speaking MCP Apps", f"{len(html)} bytes")

plan_view = ai.call("deploy_plan_get", {})
say(plan_view["source"].endswith("(DEVAGOTCHI_DEPLOY_PLAN)"), "the plan says where it came from", plan_view["source"])
started_run = ai.call("deploy_run_start", {"model": "a scripted test client"})
run_id = started_run["run"]["run"]
view_url = started_run["view_url"]
say(view_url.startswith("http://127.0.0.1:") and "?t=" in view_url, "the run's page is on this computer, by a one-time link", view_url.split("?")[0])

# ---- the operator: the run's page, with the link's session ------------------------------------
jar = http.cookiejar.CookieJar()
web = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(jar))
page = web.open(view_url)
say(page.status == 200 and page.url.endswith(f"/deploy/{run_id}"), "the link opens the page and leaves the address bar clean", page.url)
origin = view_url.split("/deploy/")[0]
try:
    web.open(view_url)
    say(False, "the link opens only once")
except urllib.error.HTTPError as error:
    say(error.code == 403, "the link opens only once", str(error.code))
session = next(c.value for c in jar if c.name == "deploy_session")


def state():
    with web.open(f"{origin}/deploy/{run_id}/state") as answer:
        return json.loads(answer.read())


def act(action, step=None):
    body = json.dumps({"action": action, **({"step": step} if step else {})}).encode()
    request = urllib.request.Request(f"{origin}/deploy/{run_id}/act", data=body, method="POST",
                                     headers={"content-type": "application/json", "origin": origin})
    with web.open(request) as answer:
        view = json.loads(answer.read())
    print(f"     operator: {action} {step or ''}".rstrip(), flush=True)
    return view


# ---- the browser: the same page, at a phone's width and a computer's ---------------------------
browser = shots = None
if args.shots:
    from playwright.sync_api import sync_playwright
    shots = pathlib.Path(args.shots)
    shots.mkdir(parents=True, exist_ok=True)
    playwright = sync_playwright().start()
    browser = playwright.chromium.launch()
    pages = {}
    for width, height in ((390, 844), (1280, 900)):
        context = browser.new_context(viewport={"width": width, "height": height}, color_scheme="dark" if width == 390 else "light")
        context.add_cookies([{"name": "deploy_session", "value": session, "url": f"{origin}/deploy/{run_id}"}])
        tab = context.new_page()
        tab.goto(f"{origin}/deploy/{run_id}")
        pages[width] = tab


def shoot(stage):
    if not browser:
        return
    for width, tab in pages.items():
        tab.wait_for_timeout(900)
        tab.screenshot(path=str(shots / f"{stage}-{width}.png"), full_page=True)
    print(f"     shot: {stage}", flush=True)


# ---- the run ------------------------------------------------------------------------------------
shoot("01-started")
first = next(s for s in state()["steps"] if s["state"] not in ("done", "skipped"))
if first["id"] == "prepare_vm":
    # The server is made already: the optional step that makes one is the operator's to leave out.
    say("skip" in first["acts"], "making a VM is the operator's to leave out")
    act("skip", "prepare_vm")
answers = {"edition": "self-hosted", "domain": "hub.example.test", "server": "deploy-target", "ssh_user": "deploy", "ssh_auth": "key",
           "owner_email": "owner@example.test", "mail_provider": "smtp", "public_ip": "192.0.2.10"}
refusal = ai.call("deploy_step_report", {"run": run_id, "step": "ask", "outcome": "done", "note": "x",
                                         "inputs": {**answers, "dns_token": "not-a-real-token-1234"}}, refused="deploy_input_secret")
view = ai.call("deploy_step_report", {"run": run_id, "step": "ask", "outcome": "done",
                                      "note": "The operator said these in the chat.", "inputs": answers})
say(view["turn"] == "operator", "the answers wait for the operator's yes", view["next"])
shoot("02-answers")
view = act("confirm", "ask")
current = next(s for s in view["steps"] if s["state"] not in ("done", "skipped"))
say("approve_plan" in view["acts"], "the whole plan waits for the operator's approval", view["next"])
refusal = ai.call("deploy_step_run", {"run": run_id, "step": current["id"]}, refused="deploy_plan_unapproved")
shoot("03-plan")
view = act("approve_plan")

secrets = [view_url.split("?t=")[1], session]
stages = {"preflight": "04-preflight", "install": "05-install"}
seen_running = set()
deadline = time.time() + 60 * 40
while time.time() < deadline:
    view = ai.call("deploy_run_get", {"run": run_id})
    current = next((s for s in view["steps"] if s["state"] not in ("done", "skipped")), None)
    if current is None or current["id"] == args.until:
        break
    if view["state"] == "failed":
        failed = next(s for s in view["steps"] if s["state"] == "failed")
        shoot("99-failed")
        say(False, f"step {failed['id']}", (failed.get("reason") or "") + " " + (failed.get("next") or ""))
    sid, sstate = current["id"], current["state"]
    if view["turn"] == "ai" and sstate in ("next", "checking"):
        if current["kind"] == "operator" and sstate == "next":
            break
        print(f"     ai: deploy_step_run {sid}", flush=True)
        view = ai.call("deploy_step_run", {"run": run_id, "step": sid, "wait_seconds": 20})
    elif sstate == "awaiting_approval":
        shoot(stages.get(sid, sid) + "-shown")
        view = act("run", sid)
    elif sstate == "running":
        if sid not in seen_running:
            seen_running.add(sid)
            time.sleep(4)
            shoot(stages.get(sid, sid) + "-running")
        view = ai.call("deploy_run_wait", {"run": run_id, "wait_seconds": 30})
    elif sstate == "awaiting_operator" and ("skip" in current["acts"]):
        view = act("skip", sid)
    elif sstate in ("awaiting_operator", "next"):
        break
    else:
        view = ai.call("deploy_run_wait", {"run": run_id, "wait_seconds": 10})

view = ai.call("deploy_run_get", {"run": run_id})
say(bool(view.get("claim_url")), "the install printed the operator's claim link", view.get("claim_url", ""))
claim = next(s for s in view["steps"] if s["id"] == "claim")
say(claim["state"] == "awaiting_operator", "the claim is the operator's, with its link", claim["links"][0].get("url", "") if claim["links"] else "")
shoot("06-claim")
record = pathlib.Path(view["record"]).read_text(encoding="utf-8")
say(all(secret not in record for secret in secrets), "the run's record holds no key of the page")
whole = (home / "transcript.jsonl").read_text(encoding="utf-8")
say("PRIVATE KEY" not in whole and "PRIVATE KEY" not in record, "no private key reached the AI or the record")
lines = [json.loads(line) for line in record.splitlines()]
say(lines[0]["type"] == "run" and any(line["type"] == "output" for line in lines), "the run's record holds every event and every command's output", f"{len(lines)} lines")
print(f"     record: {view['record']}\n     transcript: {home / 'transcript.jsonl'}\n     claim: {view.get('claim_url')}")
if browser:
    browser.close()
    playwright.stop()
ai.close()
stop_broker()
if not args.keep:
    subprocess.run(["docker", "rm", "-f", container], capture_output=True)
print(f"PASS the server was set up through the deploy tools to its claim, in {round(time.time() - started)} s")
