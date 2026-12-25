#!/usr/bin/env python3
"""A server reached by SSH password, set up without the password passing through the AI (POA&M 324):
the engine of `devagotchi mcp --deploy`, driven as a plain MCP client (the AI) and through the run's
page (the operator), against an Ubuntu container whose SSH daemon takes passwords
(tests/fixtures/password_target), no key anywhere:

    python tests/deploy_password.py --devagotchi target/debug/devagotchi [--port 2224] [--keep]

- The operator types the password in the run's page field: it is kept on this computer by its
  Vaultix-shaped reference (vaultix://local/setup/servers/<server>#<NAME>), its key in the OS
  keychain (Windows Credential Manager here). The AI's tools list the reference only, and refuse
  the value as an answer.
- A wrong password first: the first step on the server (server_login, POA&M 320) fails in words
  that name the saved secret; the operator types the right one in the same field and presses Try
  again.
- Every command on the server signs in with it through ssh's askpass (this binary): the operator's
  own key is made on this computer, put on the server, proven alone, and password logins are
  turned off, each shown first and run on the operator's press.
- Seen from outside: a password login is refused now, the key signs in, sshd -T says
  passwordauthentication no.
- Then a server handed over as root with its password (POA&M 320's admin flow): signed in with
  root's password, the operator's key put on root, the admin made with that key (`same`), proven,
  root's login and passwords closed, and from then on every step signs in as the admin with keys
  alone (ssh_auth becomes key; ssh_passwords_off is skipped).
- No password is in any file of the state folder (the run's record, the broker's journal, the
  logs), any answer of any tool, any page or any output.

The plan is the one this build carries. Nothing of the product is installed: the run stops at the
preflight. The container and the image it builds are removed at the end unless --keep, and the
secret is removed (its key goes from the keychain with it). Each check prints PASS or FAIL;
the first FAIL exits 1.
"""
import argparse
import atexit
import http.cookiejar
import json
import os
import pathlib
import subprocess
import tempfile
import time
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
parser = argparse.ArgumentParser()
parser.add_argument("--devagotchi", required=True)
parser.add_argument("--port", type=int, default=2224)
parser.add_argument("--ubuntu", default="24.04")
parser.add_argument("--keep", action="store_true", help="leave the container and the image")
args = parser.parse_args()
DEVAGOTCHI = str(pathlib.Path(args.devagotchi).resolve())

home = pathlib.Path(tempfile.mkdtemp(prefix="deploy-password-")).resolve()
IMAGE = "dvg-password-target:test"
CONTAINER = f"dvg-password-{os.getpid()}"
HOST = "password-target"
# Made here, for this run only: never a real one.
PASSWORD = "Dvg-" + os.urandom(9).hex()
WRONG = "Wrong-" + os.urandom(6).hex()
ROOT_PASSWORD = "Root-" + os.urandom(9).hex()
NAME = "PASSWORD_TARGET_SSH_PASSWORD"
FOLDER = "servers/password-target"
REFERENCE = f"vaultix://local/setup/{FOLDER}#{NAME}"
said = []  # every answer and page the AI or the operator saw, searched for the password at the end
cleaned = False


def docker(*words):
    return subprocess.run(["docker", *words], capture_output=True, text=True)


def say(ok, what, detail=""):
    print(("PASS " if ok else "FAIL ") + what + (f": {detail}" if detail else ""), flush=True)
    if not ok:
        cleanup()
        raise SystemExit(1)


def cleanup():
    """Once, however the script ends: the client, the vault's secret, the broker, the container."""
    global cleaned
    if cleaned:
        return
    cleaned = True
    if "ai" in globals():
        ai.close()
    subprocess.run([DEVAGOTCHI, "secret", "remove", REFERENCE], env=env, capture_output=True)
    stop_broker()
    if not args.keep:
        docker("rm", "-f", CONTAINER)
        docker("rmi", "-f", IMAGE)


def stop_broker():
    state_dir = str(home / "state")
    if os.name == "nt":
        script = ("Get-CimInstance Win32_Process -Filter \"Name='devagotchi.exe'\" | "
                  f"Where-Object {{ $_.CommandLine -like '*{state_dir}*' }} | "
                  "ForEach-Object { Stop-Process -Id $_.ProcessId -Force }")
        subprocess.run(["powershell", "-NoProfile", "-Command", script], capture_output=True)
    else:
        subprocess.run(["pkill", "-f", f"devagotchi start --state-dir {state_dir}"], capture_output=True)


atexit.register(cleanup)

# ---- this computer: a home of its own (its ~/.ssh), the SSH configuration every command reads ----
user_home = home / "home"
(user_home / ".ssh").mkdir(parents=True)
key = user_home / ".ssh" / "id_ed25519"
known = home / "known_hosts"
config = home / "ssh_config"
with open(config, "w", encoding="utf-8", newline="\n") as out:
    out.write(f"Host {HOST}\n  HostName 127.0.0.1\n  Port {args.port}\n  IdentityFile {key.as_posix()}\n"
              f"  IdentitiesOnly yes\n  UserKnownHostsFile {known.as_posix()}\n")
OPENSSH = r"C:\Windows\System32\OpenSSH" if os.name == "nt" else ""
SSH = [os.path.join(OPENSSH, "ssh.exe") if OPENSSH else "ssh", "-F", config.as_posix(),
       "-o", "StrictHostKeyChecking=accept-new", "-o", "ConnectTimeout=10"]
env = dict(os.environ)
env.update({
    "HOME": str(user_home),
    "DEVAGOTCHI_STATE_DIR": str(home / "state"),
    "DEVAGOTCHI_CONFIG_DIR": str(home / "config"),
    "DEVAGOTCHI_BROKER_CONFIG": str(home / "config" / "broker.json"),
    "DEVAGOTCHI_DEPLOY_SSH_CONFIG": config.as_posix(),
})
env.pop("DEVAGOTCHI_DEPLOY_PLAN", None)
env.pop("DEVAGOTCHI_ASKPASS", None)
if OPENSSH:
    env["PATH"] = OPENSSH + ";" + env["PATH"]

# ---- the server: a password, and no key ------------------------------------------------------------
built = docker("build", "-q", "--build-arg", f"UBUNTU={args.ubuntu}", "-t", IMAGE, str(ROOT / "tests" / "fixtures" / "password_target"))
say(built.returncode == 0, f"the server image: Ubuntu {args.ubuntu}, sshd taking passwords", built.stderr.strip()[-300:])


def fresh_server(root_password=None):
    """A new container: keeper's password, root's too when given, no key anywhere."""
    docker("rm", "-f", CONTAINER)
    known.unlink(missing_ok=True)
    more = ["-e", f"ROOT_PASSWORD={root_password}"] if root_password else []
    started = docker("run", "-d", "--name", CONTAINER, "-p", f"127.0.0.1:{args.port}:22", "-e", f"PASSWORD={PASSWORD}", *more, IMAGE)
    say(started.returncode == 0, "a fresh server" + (", root with a password" if root_password else ""), started.stderr.strip())
    user = "root" if root_password else "keeper"
    deadline = time.time() + 30
    while time.time() < deadline:
        probe = subprocess.run([*SSH, "-o", "BatchMode=yes", f"{user}@{HOST}", "true"], capture_output=True, text=True)
        if "Permission denied" in probe.stderr:
            break
        time.sleep(1)
    say("Permission denied" in probe.stderr and "password" in probe.stderr,
        f"it takes SSH, and no key this computer holds signs in as {user}", probe.stderr.strip()[-120:])


fresh_server()


# ---- the AI: a plain MCP client on `devagotchi mcp --deploy` --------------------------------------
class Client:
    def __init__(self):
        self.proc = subprocess.Popen([DEVAGOTCHI, "mcp", "--deploy"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                     stderr=open(home / "adapter.log", "a", encoding="utf-8"), text=True, encoding="utf-8",
                                     bufsize=1, env=env)
        self.id = 0
        self.rpc("initialize", {"protocolVersion": "2025-06-18", "capabilities": {},
                                "clientInfo": {"name": "deploy-password-test", "version": "1"}})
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
            said.append(line)
            reply = json.loads(line)
            if reply.get("id") == self.id:
                return reply

    def call(self, tool, arguments, refused=None):
        result = self.rpc("tools/call", {"name": tool, "arguments": arguments}).get("result", {})
        answer = json.loads(next((b["text"] for b in result.get("content", []) if b.get("type") == "text"), "{}"))
        if refused is not None:
            say(result.get("isError") and answer.get("code") == refused, f"{tool} refuses with {refused}", answer.get("message", "")[:120])
        elif result.get("isError"):
            say(False, f"{tool} answered", json.dumps(answer)[:300])
        return answer

    def close(self):
        if self.proc.poll() is None:
            self.proc.stdin.close()
            self.proc.wait(timeout=30)


ai = Client()
tools = ai.rpc("tools/list", {})["result"]["tools"]
names = [tool["name"] for tool in tools]
say("deploy_secret_list" in names and "deploy_secret_ask" in names, "the deploy mode serves the vault's tools")


class Operator:
    """The run's page, as the operator's browser holds it: the one-time link, then its session."""

    def __init__(self, view_url):
        self.web = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(http.cookiejar.CookieJar()))
        try:
            self.web.open(view_url)
        except urllib.error.HTTPError as error:
            if error.code != 503:  # a build without the UI: the session is still given
                raise
        self.origin, rest = view_url.split("/deploy/")
        self.run = rest.split("?")[0]

    def post(self, path, body):
        request = urllib.request.Request(f"{self.origin}/deploy/{self.run}/{path}", data=json.dumps(body).encode(), method="POST",
                                         headers={"content-type": "application/json", "origin": self.origin})
        try:
            with self.web.open(request) as answer:
                text = answer.read().decode()
        except urllib.error.HTTPError as error:
            text = error.read().decode()
        said.append(text)
        return json.loads(text)

    def act(self, action, step=None):
        print(f"     operator: {action} {step or ''}".rstrip(), flush=True)
        return self.post("act", {"action": action, **({"step": step} if step else {})})

    def type_secret(self, reference, value):
        print(f"     operator: types {reference} in its field", flush=True)
        return self.post("secret", {"reference": reference, "value": value})

    def record(self):
        with self.web.open(f"{self.origin}/deploy/{self.run}/record") as answer:
            text = answer.read().decode()
        said.append(text)
        return text


def find(view, sid):
    return next(s for s in view["steps"] if s["id"] == sid)


def output(step):
    return "\n".join(c["output"] for c in step["commands"])


started = ai.call("deploy_run_start", {"model": "a scripted test client"})
run = started["run"]["run"]
operator = Operator(started["view_url"])
operator.act("skip", "prepare_vm")
answers = {"edition": "self-hosted", "domain": "hub.example.test", "server": HOST, "ssh_user": "keeper", "ssh_auth": "password",
           "owner_email": "owner@example.test", "mail_provider": "smtp", "public_ip": "192.0.2.10"}
ai.call("deploy_step_report", {"run": run, "step": "ask", "outcome": "done", "note": "Said in the chat.",
                               "inputs": {**answers, "ssh_password": PASSWORD}}, refused="deploy_input_secret")
ai.call("deploy_step_report", {"run": run, "step": "ask", "outcome": "done", "note": "Said in the chat.", "inputs": answers})
operator.act("confirm", "ask")

view = ai.call("deploy_run_get", {"run": run})
step = find(view, "ssh_password")
ask = step.get("secret") or {}
say(step["state"] == "awaiting_operator" and ask.get("reference") == REFERENCE,
    "the password step asks by its reference", str(ask.get("reference")))
listed = ai.call("deploy_secret_list", {})
say(listed["secrets"] == [], "the AI's list: nothing kept yet", listed["key"])
refused = operator.act("confirm", "ssh_password")
say(refused.get("error", {}).get("code") == "deploy_secret_missing", "I've done it, with nothing typed, is refused")

# A wrong one first, as a person types it.
view = operator.type_secret(REFERENCE, WRONG)
say(find(view, "ssh_password")["state"] == "done", "saving it in the field does the step")
listed = ai.call("deploy_secret_list", {})
say([s["reference"] for s in listed["secrets"]] == [REFERENCE], "the AI's list: the reference, no value", listed["key"])
if os.name == "nt":
    say("Windows Credential Manager" in listed["key"], "its key is kept by Windows Credential Manager", listed["key"])
asked = ai.call("deploy_secret_ask", {"run": run, "name": NAME, "folder": FOLDER, "why": "The server's SSH password."})
say(asked["saved"] and "view_url" not in asked, "asked for again, it is saved already: no field")
operator.act("approve_plan")


def drive(until, press=(), admin=None):
    """The AI runs its steps, the operator presses Run it on each shown first and confirms the
    answers the AI repeats back (`admin`), until `until` or a hold."""
    deadline = time.time() + 600
    while time.time() < deadline:
        view = ai.call("deploy_run_get", {"run": run})
        current = next((s for s in view["steps"] if s["state"] not in ("done", "skipped")), None)
        if view["state"] == "failed" or current is None or current["id"] == until:
            return view
        sid, state = current["id"], current["state"]
        if state == "next" and current["kind"] != "operator" or state == "checking":
            print(f"     ai: deploy_step_run {sid}", flush=True)
            ai.call("deploy_step_run", {"run": run, "step": sid, "wait_seconds": 30})
        elif state == "awaiting_operator" and current["asks"] and not current["answered"] and admin:
            ai.call("deploy_step_report", {"run": run, "step": sid, "outcome": "done", "note": "Said in the chat.", "inputs": admin})
        elif state == "awaiting_operator" and current["asks"] and current["answered"]:
            operator.act("confirm", sid)
        elif state == "awaiting_approval" and sid in press:
            operator.act("run", sid)
        elif state == "running":
            ai.call("deploy_run_wait", {"run": run, "wait_seconds": 30})
        else:
            return view
    say(False, f"the run settled before {until}")


view = drive("ssh_key_login", press=("ssh_key_install",))
make = find(view, "ssh_key")
say(make["state"] == "done" and "ssh_public_key=ssh-ed25519 " in output(make), "the operator's key, made on this computer", output(make).strip().splitlines()[0])
say(key.exists() and key.with_suffix(".pub").exists(), "it is ~/.ssh/id_ed25519, where ssh looks by itself")
# The first step on the server, the one that finds who it signs in as, meets the wrong password.
install = find(view, "server_login")
say(view["state"] == "failed" and install["state"] == "failed", "with the wrong password the first step on the server fails", install.get("reason", "")[:160])
say(REFERENCE in install.get("reason", "") and REFERENCE in install.get("next", ""), "in words that name the saved password", install.get("next", "")[:160])
say(any(REFERENCE in c["shown"] for c in install["commands"]) and all(PASSWORD not in c["shown"] and WRONG not in c["shown"] for c in install["commands"]),
    "the command shown names the secret, never a value", install["commands"][0]["shown"][:140])

# The right one, in the same field, then Try again.
view = operator.type_secret(REFERENCE, PASSWORD)
say(view["state"] == "failed" and any("Saved " + REFERENCE in e["words"] for e in view["events"]), "typed again in its field while the run holds")
operator.act("retry", "server_login")
view = drive("preflight", press=("ssh_key_install", "ssh_passwords_off"))
for sid, line in [("server_login", "login=sudo"), ("ssh_key_install", "ssh_key=installed"), ("ssh_key_login", "key_login=keeper"), ("ssh_passwords_off", "password_login=closed")]:
    step = find(view, sid)
    say(step["state"] == "done" and line in output(step), f"{sid}: {line}",
        (step.get("reason") or "") + " | " + " / ".join(output(step).strip().splitlines()[-4:]))
install, login, off = (find(view, sid) for sid in ("ssh_key_install", "ssh_key_login", "ssh_passwords_off"))
say(all(c["shown"].endswith("through ssh's askpass") for c in install["commands"]), "the key was put on the server signed in with the saved password")
say(not any("askpass" in c["shown"] for c in login["commands"] + off["commands"]), "the proof and the change signed in with the key alone")
say(any("Check that sudo needs no password" == c["label"] for c in off["commands"]), "password logins were turned off through sudo, shown first")

# ---- seen from outside --------------------------------------------------------------------------------
by_key = subprocess.run([*SSH, "-o", "BatchMode=yes", f"keeper@{HOST}", "id -un"], capture_output=True, text=True)
say(by_key.returncode == 0 and by_key.stdout.strip() == "keeper", "the key signs in, from this computer's own ssh", by_key.stderr.strip()[-120:])
by_password = subprocess.run([DEVAGOTCHI, "secret", "ssh", REFERENCE, "--", SSH[0], *SSH[1:], "-o", "PubkeyAuthentication=no",
                              "-o", "PreferredAuthentications=password,keyboard-interactive", "-o", "NumberOfPasswordPrompts=1",
                              f"keeper@{HOST}", "true"], capture_output=True, text=True, env=env)
said.append(by_password.stdout + by_password.stderr)
say(by_password.returncode == 255 and "Permission denied" in by_password.stderr, "a password login is refused now, the right password and all",
    by_password.stderr.strip()[-120:])
sshd = docker("exec", CONTAINER, "sh", "-c", "sshd -T | grep -E '^(passwordauthentication|kbdinteractiveauthentication) '").stdout
say("passwordauthentication no" in sshd and "kbdinteractiveauthentication no" in sshd, "sshd -T", sshd.strip().replace("\n", ", "))
keys = docker("exec", CONTAINER, "cat", "/home/keeper/.ssh/authorized_keys").stdout
say(key.with_suffix(".pub").read_text().strip() in keys, "the operator's key is in keeper's authorized_keys")

# ---- root with its password, as a provider hands a server over: row 320's admin, then keys alone ----
fresh_server(ROOT_PASSWORD)
started = ai.call("deploy_run_start", {"model": "a scripted test client"})
run = started["run"]["run"]
operator = Operator(started["view_url"])
operator.act("skip", "prepare_vm")
ai.call("deploy_step_report", {"run": run, "step": "ask", "outcome": "done", "note": "Said in the chat.",
                               "inputs": {**answers, "ssh_user": "root"}})
operator.act("confirm", "ask")
view = operator.type_secret(REFERENCE, ROOT_PASSWORD)
say(find(view, "ssh_password")["state"] == "done", "root's password, typed in the same field")
operator.act("approve_plan")
view = drive("preflight", press=("ssh_key_install", "admin_make", "root_close"), admin={"admin_user": "keeper2", "admin_ssh": "same"})
say(view["state"] == "running" and "login=root" in output(find(view, "server_login")), "signed in as root with its password, the server says login=root",
    " ".join(f"{s['id']}={s['state']}" for s in view["steps"] if s["state"] == "failed") + " " + str(find(view, "server_login").get("reason")))
for sid in ("ssh_key_install", "ssh_key_login", "admin_ask", "admin_make", "admin_login", "root_close"):
    say(find(view, sid)["state"] == "done", f"{sid} done", (find(view, sid).get("reason") or "")[:160])
values = {i["id"]: i.get("value") for i in view["inputs"]}
say(values.get("ssh_user") == "keeper2" and values.get("ssh_auth") == "key", "from the admin's login on, every step signs in as keeper2 with keys alone",
    f"ssh_user={values.get('ssh_user')} ssh_auth={values.get('ssh_auth')}")
say(find(view, "ssh_passwords_off")["state"] == "skipped", "root_close closed passwords already: ssh_passwords_off is skipped")
say(not any("askpass" in c["shown"] for sid in ("admin_login", "root_close") for c in find(view, sid)["commands"]),
    "the admin's own login and root's closing used no password")
refused = subprocess.run([*SSH, "-o", "BatchMode=yes", f"root@{HOST}", "true"], capture_output=True, text=True)
say(refused.returncode == 255 and "Permission denied" in refused.stderr, "root's SSH login is refused now", refused.stderr.strip()[-100:])
admin = subprocess.run([*SSH, "-o", "BatchMode=yes", f"keeper2@{HOST}", "sudo -n id -un"], capture_output=True, text=True)
say(admin.returncode == 0 and admin.stdout.strip() == "root", "the admin signs in with the operator's key and becomes root", admin.stderr.strip()[-100:])
by_root_password = subprocess.run([DEVAGOTCHI, "secret", "ssh", REFERENCE, "--", SSH[0], *SSH[1:], "-o", "PubkeyAuthentication=no",
                                   "-o", "PreferredAuthentications=password,keyboard-interactive", f"root@{HOST}", "true"],
                                  capture_output=True, text=True, env=env)
said.append(by_root_password.stdout + by_root_password.stderr)
say(by_root_password.returncode == 255, "root's password signs in no more", by_root_password.stderr.strip()[-100:])

# ---- the password is nowhere ------------------------------------------------------------------------
said.append(operator.record())
said.append(subprocess.run([DEVAGOTCHI, "secret", "list", "--json"], capture_output=True, text=True, env=env).stdout)
answers_hold = [text[:80] for text in said if PASSWORD in text or WRONG in text or ROOT_PASSWORD in text]
say(not answers_hold, f"no answer of any tool, page, record or output holds a password ({len(said)} read)", str(answers_hold[:2]))
# The broker holds its lock and journal open while it runs: stopped first, then every file read.
ai.close()
stop_broker()
time.sleep(2)
holders = []
for path in home.rglob("*"):
    if path.is_file():
        data = path.read_bytes()
        if any(p.encode() in data for p in (PASSWORD, WRONG, ROOT_PASSWORD)):
            holders.append(str(path.relative_to(home)))
say(not holders, f"no file of the state folder, the logs, the record or the broker's journal holds it ({sum(1 for p in home.rglob('*') if p.is_file())} files)", str(holders))
sealed = home / "state" / ".userdata" / "secrets" / "local" / "setup" / "servers" / "password-target" / f"{NAME}.sealed"
say(sealed.is_file() and json.loads(sealed.read_text())["reference"] == REFERENCE, "kept sealed at its reference's own words", str(sealed.relative_to(home)))

cleanup()
gone = subprocess.run([DEVAGOTCHI, "secret", "list", "--json"], capture_output=True, text=True, env=env)
say(json.loads(gone.stdout)["secrets"] == [], "removed at the end: nothing is kept, its key forgotten")
print("PASS a server reached by password, as a user and as root, set up without the password passing through the AI: key installed, passwords off")
