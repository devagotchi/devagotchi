#!/usr/bin/env python3
"""Who the setup run signs in as (POA&M 320), proven against throwaway servers: the engine of
`devagotchi mcp --deploy`, driven as a plain MCP client (the AI) and through the run's page (the
operator), against an Ubuntu container with an SSH daemon (tests/fixtures/sign_in_target), a fresh
one for each way in:

    python tests/deploy_sign_in.py --devagotchi target/debug/devagotchi [--port 2223] [--ubuntu 26.04] [--keep]

- root: the run asks for the admin, makes it, proves the admin's own login with sudo -n, closes
  root's SSH login and password logins, and signs in as the admin from then on (the preflight
  says root=sudo). Seen from outside: root is refused, the admin signs in and becomes root, a
  password login is refused.
- root, the admin given a key this computer does not hold: the admin's login fails, the run holds
  with the plan's words, and root still signs in: nothing about root changed.
- helper, whose sudo asks no password: straight on to the preflight, every root step skipped.
- asker, whose sudo asks a password: the run stops at the operator's line; the test runs that line
  as the operator would, its password typed at sudo's own prompt in the line's terminal, then
  presses I've done it, and the check passes.
- plain, with no sudo: the run stops with the operator's steps; the test pastes the step's lines in
  a root shell (docker exec), as the step says, and the check passes.
Then the preflight alone on the systems it takes, warns about and refuses.

The plan is the one this build carries. Nothing of the product is installed: each run stops when
the install waits for the operator's yes. Every container, and every image this script pulled or
built, is removed at the end unless --keep. Each check prints PASS or FAIL; the first FAIL exits 1.
"""
import argparse
import atexit
import http.cookiejar
import json
import os
import pathlib
import shlex
import subprocess
import tempfile
import time
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
parser = argparse.ArgumentParser()
parser.add_argument("--devagotchi", required=True)
parser.add_argument("--port", type=int, default=2223)
parser.add_argument("--ubuntu", default="26.04")
parser.add_argument("--keep", action="store_true", help="leave the last container and the images")
args = parser.parse_args()

home = pathlib.Path(tempfile.mkdtemp(prefix="deploy-sign-in-")).resolve()
IMAGE = "dvg-sign-in-target:test"
CONTAINER = f"dvg-sign-in-{os.getpid()}"
HOST = "sign-in-target"
pulled = []
cleaned = False


def docker(*words, check=False):
    return subprocess.run(["docker", *words], capture_output=True, text=True, check=check)


def say(ok, what, detail=""):
    print(("PASS " if ok else "FAIL ") + what + (f": {detail}" if detail else ""), flush=True)
    if not ok:
        cleanup()
        raise SystemExit(1)


def cleanup():
    """Once, however the script ends: the client, its broker, then what Docker holds for it."""
    global cleaned
    if cleaned:
        return
    cleaned = True
    if "ai" in globals():
        ai.close()
    stop_broker()
    if args.keep:
        return
    docker("rm", "-f", CONTAINER)
    for image in [IMAGE, *pulled]:
        docker("rmi", "-f", image)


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


atexit.register(cleanup)


def have(image):
    return docker("image", "inspect", image).returncode == 0


# ---- the keys, the SSH configuration every deploy command reads, the image ------------------------
ssh_dir = home / "ssh"
ssh_dir.mkdir()
key, other = ssh_dir / "key", ssh_dir / "other"
for path in (key, other):
    subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "deploy-sign-in-test", "-f", str(path)], check=True)
    if os.name == "nt":
        # Windows' OpenSSH refuses a key others may read: this user alone.
        subprocess.run(["icacls", str(path), "/inheritance:r", "/grant:r", f"{os.environ['USERNAME']}:F"], check=True, capture_output=True)
known = ssh_dir / "known_hosts"
config = ssh_dir / "config"
config.write_text(f"Host {HOST}\n  HostName 127.0.0.1\n  Port {args.port}\n  IdentityFile {key.as_posix()}\n"
                  f"  IdentitiesOnly yes\n  UserKnownHostsFile {known.as_posix()}\n", encoding="utf-8")
SSH = [r"C:\Windows\System32\OpenSSH\ssh.exe" if os.name == "nt" else "ssh", "-F", config.as_posix(),
       "-o", "BatchMode=yes", "-o", "StrictHostKeyChecking=accept-new", "-o", "ConnectTimeout=10"]

if not have(f"ubuntu:{args.ubuntu}"):
    pulled.append(f"ubuntu:{args.ubuntu}")
built = docker("build", "-q", "--build-arg", f"UBUNTU={args.ubuntu}", "-t", IMAGE, str(ROOT / "tests" / "fixtures" / "sign_in_target"))
say(built.returncode == 0, f"the server image: Ubuntu {args.ubuntu}, sshd, sudo-rs", built.stderr.strip()[-300:])


def fresh_server():
    docker("rm", "-f", CONTAINER)
    known.unlink(missing_ok=True)
    run = docker("run", "-d", "--name", CONTAINER, "-p", f"127.0.0.1:{args.port}:22",
                 "-e", "AUTHORIZED_KEY=" + key.with_suffix(".pub").read_text().strip(), IMAGE)
    say(run.returncode == 0, "a fresh server", run.stderr.strip())
    deadline = time.time() + 30
    while time.time() < deadline:
        if ssh("root", "true").returncode == 0:
            return
        time.sleep(1)
    say(False, "the fresh server takes SSH")


def ssh(user, command, *more):
    return subprocess.run([*SSH, *more, f"{user}@{HOST}", command], capture_output=True, text=True)


# ---- the AI: a plain MCP client on `devagotchi mcp --deploy` ----------------------------------------
env = dict(os.environ)
env.update({
    "DEVAGOTCHI_STATE_DIR": str(home / "state"),
    "DEVAGOTCHI_CONFIG_DIR": str(home / "config"),
    "DEVAGOTCHI_BROKER_CONFIG": str(home / "config" / "broker.json"),
    "DEVAGOTCHI_DEPLOY_SSH_CONFIG": config.as_posix(),
})
env.pop("DEVAGOTCHI_DEPLOY_PLAN", None)
if os.name == "nt":
    env["PATH"] = r"C:\Windows\System32\OpenSSH;" + env["PATH"]


class Client:
    def __init__(self):
        self.proc = subprocess.Popen([args.devagotchi, "mcp", "--deploy"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     stderr=open(home / "adapter.log", "a", encoding="utf-8"), text=True, encoding="utf-8",
                                     bufsize=1, env=env)
        self.id = 0
        self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                "clientInfo": {"name": "deploy-sign-in-test", "version": "1"}})
        self.rpc("notifications/initialized", notify=True)

    def rpc(self, method, params=None, notify=False):
        message = {"jsonrpc": "2.0", "method": method, **({"params": params} if params is not None else {})}
        if not notify:
            self.id += 1
            message["id"] = self.id
        self.proc.stdin.write(json.dumps(message) + "\n")
        self.proc.stdin.flush()
        while not notify:
            line = self.proc.stdout.readline()
            if not line:
                raise SystemExit("the adapter closed; see " + str(home / "adapter.log"))
            reply = json.loads(line)
            if reply.get("id") == self.id:
                return reply

    def call(self, tool, arguments, refused=None):
        result = self.rpc("tools/call", {"name": tool, "arguments": arguments}).get("result", {})
        answer = json.loads(next((b["text"] for b in result.get("content", []) if b.get("type") == "text"), "{}"))
        if refused is not None:
            say(result.get("isError") and answer.get("code") == refused, f"{tool} refuses with {refused}", answer.get("message", ""))
        elif result.get("isError"):
            say(False, f"{tool} answered", json.dumps(answer))
        return answer

    def close(self):
        if self.proc.poll() is None:
            self.proc.stdin.close()
            self.proc.wait(timeout=30)


ai = Client()


class Operator:
    """The run's page, as the operator's browser holds it: the one-time link, then its session."""

    def __init__(self, view_url):
        self.web = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(http.cookiejar.CookieJar()))
        try:
            self.web.open(view_url)
        except urllib.error.HTTPError as error:
            # A build made without the UI (no DEVAGOTCHI_UI_EMBED) has no view to draw: the link
            # still gives the session, and the run's state and acts are the page's JSON.
            if error.code != 503:
                raise
        self.origin, rest = view_url.split("/deploy/")
        self.run = rest.split("?")[0]

    def act(self, action, step=None):
        body = json.dumps({"action": action, **({"step": step} if step else {})}).encode()
        request = urllib.request.Request(f"{self.origin}/deploy/{self.run}/act", data=body, method="POST",
                                         headers={"content-type": "application/json", "origin": self.origin})
        with self.web.open(request) as answer:
            print(f"     operator: {action} {step or ''}".rstrip(), flush=True)
            return json.loads(answer.read())


def find(view, sid):
    return next(s for s in view["steps"] if s["id"] == sid)


def output(step):
    return "\n".join(c["output"] for c in step["commands"])


def drive(user, admin=None, fix=None, until="install"):
    """One run signed in as `user`, up to the step `until` or until the run holds: the AI does its
    steps, the operator says yes to each one shown first, and `fix(step)` does an operator's step."""
    fresh_server()
    started = ai.call("deploy_run_start", {"model": "a scripted test client"})
    run = started["run"]["run"]
    operator = Operator(started["view_url"])
    operator.act("skip", "prepare_vm")
    answers = {"edition": "self-hosted", "domain": "hub.example.test", "server": HOST, "ssh_user": user, "ssh_auth": "key",
               "owner_email": "owner@example.test", "mail_provider": "smtp", "public_ip": "192.0.2.10"}
    ai.call("deploy_step_report", {"run": run, "step": "ask", "outcome": "done", "note": "Said in the chat.", "inputs": answers})
    operator.act("confirm", "ask")
    operator.act("approve_plan")
    deadline = time.time() + 600
    while time.time() < deadline:
        view = ai.call("deploy_run_get", {"run": run})
        current = next((s for s in view["steps"] if s["state"] not in ("done", "skipped")), None)
        if view["state"] == "failed" or current is None or current["id"] == until:
            return view
        sid, state = current["id"], current["state"]
        if state in ("next", "checking") and current["kind"] != "operator" or state == "checking":
            print(f"     ai: deploy_step_run {sid}", flush=True)
            ai.call("deploy_step_run", {"run": run, "step": sid, "wait_seconds": 30})
        elif state == "awaiting_approval":
            operator.act("run", sid)
        elif state == "running":
            ai.call("deploy_run_wait", {"run": run, "wait_seconds": 30})
        elif state == "awaiting_operator" and current["asks"] and not current["answered"] and admin:
            ai.call("deploy_step_report", {"run": run, "step": sid, "outcome": "done", "note": "Said in the chat.", "inputs": admin})
        elif state == "awaiting_operator" and current["asks"] and current["answered"]:
            operator.act("confirm", sid)
        elif state == "awaiting_operator" and fix and fix(current):
            operator.act("confirm", sid)
            fix = None
        else:
            return view
    say(False, f"the run as {user} settled within its time")


def held(view):
    """Where the run stands, in words: its state, and a failed step's reason."""
    failed = [s for s in view["steps"] if s["state"] == "failed"]
    return view["state"] + "".join(f"; {s['id']}: {s.get('reason')} {s.get('next')}" for s in failed)


def skipped(view, ids):
    return all(find(view, sid)["state"] == "skipped" for sid in ids)


ROOT_STEPS = ["admin_ask", "admin_make", "admin_login", "root_close"]

# ---- root: the admin made, its login proven, root's login closed --------------------------------
view = drive("root", admin={"admin_user": "keeper", "admin_ssh": "same"})
login = find(view, "server_login")
say(view["state"] == "running" and "login=root" in output(login), "signed in as root, the server says login=root", held(view))
say(skipped(view, ["sudo_password", "no_sudo"]), "the sudo fixes are skipped for root")
say(all(find(view, sid)["state"] == "done" for sid in ROOT_STEPS), "the admin is asked, made, proven, and root's login closed")
proof = find(view, "admin_login")
say(any("keeper@" in c["shown"] for c in proof["commands"]), "the proof is a new SSH login as the admin", proof["commands"][0]["shown"])
close = find(view, "root_close")
say(any("keeper@" in c["shown"] for c in close["commands"]) and close["commands"][0]["label"] == "Make the upload's folder",
    "root's login is closed from the admin's own login")
say("root_login=closed" in output(close), "root_login=closed", output(close).strip().splitlines()[-1])
inputs = {i["id"]: i.get("value") for i in view["inputs"]}
say(inputs.get("ssh_user") == "keeper", "every later step signs in as the admin", str(inputs.get("ssh_user")))
pre = find(view, "preflight")
say("root=sudo" in output(pre) and "os_support=lts" in output(pre), "the preflight, as the admin: root=sudo, os_support=lts",
    " ".join(line for line in output(pre).splitlines() if line.startswith(("root=", "os=", "os_support=", "preflight="))))
refused = ssh("root", "true")
say(refused.returncode == 255 and "Permission denied" in refused.stderr, "root's SSH login is refused now", refused.stderr.strip()[-120:])
admin = ssh("keeper", "sudo -n true && id -un && sudo -n id -un")
say(admin.returncode == 0 and admin.stdout.split() == ["keeper", "root"], "the admin signs in with the key and becomes root", admin.stdout.strip())
password = ssh("keeper", "true", "-o", "PubkeyAuthentication=no", "-o", "PreferredAuthentications=password,keyboard-interactive")
say(password.returncode == 255, "a password login is refused", password.stderr.strip()[-120:])
config_said = docker("exec", CONTAINER, "sh", "-c", "sshd -T | grep -E '^(permitrootlogin|passwordauthentication) '").stdout
say("permitrootlogin no" in config_said and "passwordauthentication no" in config_said, "sshd -T", config_said.strip().replace("\n", ", "))

# ---- root, the admin given a key this computer does not hold: nothing about root changes --------
view = drive("root", admin={"admin_user": "keeper", "admin_ssh": other.with_suffix(".pub").read_text().strip()})
proof = find(view, "admin_login")
say(view["state"] == "failed" and proof["state"] == "failed", "the admin's login fails, and the run holds", proof.get("reason", ""))
say((proof.get("next") or "").startswith("Nothing about root was changed"), "with the plan's words", proof.get("next", ""))
say(find(view, "root_close")["state"] == "waiting", "root's login is not touched")
say(ssh("root", "true").returncode == 0, "root still signs in")

# ---- helper, sudo with no password: straight on ---------------------------------------------------
view = drive("helper")
say(view["state"] == "running" and "login=sudo\n" in output(find(view, "server_login")) + "\n", "signed in as helper, the server says login=sudo", held(view))
say(skipped(view, ["sudo_password", "no_sudo", *ROOT_STEPS]), "every root step and every sudo fix is skipped")
say(find(view, "preflight")["state"] == "done", "straight on: the preflight is done", " ".join(
    line for line in output(find(view, "preflight")).splitlines() if line.startswith(("root=", "os_support=", "preflight="))))


# ---- asker, sudo asks a password: the operator's own line, then its check -------------------------
def run_the_line(step):
    """The step's line as the operator runs it, in a terminal of its own (ssh -tt here, with this
    test's SSH configuration), the password typed at sudo's prompt there, never through the AI."""
    words = shlex.split(step["operator_runs"])
    say(words[:2] == ["ssh", "-t"] and words[2] == f"asker@{HOST}", "the operator's line is an ssh of their own", step["operator_runs"][:80])
    done = subprocess.run([*SSH[:3], "-tt", words[2], words[3]], input=b"not-typed-by-anyone-1\n", capture_output=True, timeout=60)
    said = done.stdout.decode(errors="replace").strip().replace("\r", "").splitlines()
    say(done.returncode == 0, "the operator ran the line, typing the password at sudo's prompt", " / ".join(line.strip() for line in said if line.strip())[-160:])
    return True


view = drive("asker", fix=run_the_line)
step = find(view, "sudo_password")
say(step["state"] == "done" and "sudo=ok" in output(step), "after the line, the check says sudo=ok")
say(skipped(view, ["no_sudo", *ROOT_STEPS]) and find(view, "preflight")["state"] == "done", "and the run goes on to the preflight")

# ---- plain, no sudo: the run stops with the steps ---------------------------------------------------
view = drive("plain")
step = find(view, "no_sudo")
say(step["state"] == "awaiting_operator" and "Stop the run" in step["what"] and "plain" in step["operator_runs"],
    "signed in as a user without sudo, the run stops with the steps", step["what"][:90])


def paste_as_root(step):
    # Bytes, LF as a terminal sends them: a text pipe on Windows would add a CR to every line.
    pasted = subprocess.run(["docker", "exec", "-i", CONTAINER, "sh", "-e"], input=(step["operator_runs"] + "\n").encode(), capture_output=True)
    said = (pasted.stdout + pasted.stderr).decode(errors="replace").strip()
    say(pasted.returncode == 0, "the step's lines, pasted in a root shell, run", said[-160:])
    return True


view = drive("plain", fix=paste_as_root)
say(find(view, "no_sudo")["state"] == "done" and find(view, "preflight")["state"] == "done", "then its check passes and the run goes on")

# ---- the preflight alone, on the systems it takes, warns about and refuses ------------------------
compose = (ROOT / "deploy" / "compose").as_posix()
for image, support, verdict in [(f"ubuntu:{args.ubuntu}", "os_support=lts", "preflight=ready"),
                                ("ubuntu:26.10", "os_support=interim", "warn=this is Ubuntu 26.10, an interim release"),
                                ("ubuntu:20.04", "os_support=no", "preflight=missing"),
                                ("debian:13", "os_support=stable", "preflight=ready")]:
    if not have(image):
        pulled.append(image)
    seen = subprocess.run(["docker", "run", "--rm", "-v", f"{compose}:/compose:ro", image, "bash", "/compose/preflight.sh"],
                          capture_output=True, text=True, env={**os.environ, "MSYS_NO_PATHCONV": "1"})
    lines = seen.stdout.splitlines()
    said = [line for line in lines if line.startswith(("os=", "os_support=", "missing=this is", "warn=this is", "preflight="))]
    say(support in lines and any(line.startswith(verdict) for line in lines), f"the preflight on {image}", " | ".join(said))

cleanup()
print("PASS who the run signs in as: root, a sudo user, a user whose sudo asks a password, and one without sudo")
