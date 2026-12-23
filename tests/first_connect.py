#!/usr/bin/env python3
"""The solo journey as one test (plugins plan F7; solo-release B6): what one person does, from
the install line to the token numbers, on this machine with this build.

1. Install. The README's one line for this system (free-edition D8) runs as a person runs it,
   against this build staged as a release on 127.0.0.1, into a throwaway home
   (tests/first_connect_install.py): it fetches this machine's archive, checks it against
   SHA256SUMS, starts the broker and ends with `devagotchi setup`, whose own check answers.
2. A client connects. A self-hosted hub (`auth.mode hub`, one tenant, on Postgres) is claimed by
   its owner as ADR 0020 has it, over the claim page's own calls: the link `devagotchi hub
   claim-link` prints, the built-in account's password, then their own master account (a
   username, an email and a password; the hub's own sign-in, the identity provider the browser
   tests use). An AI client connects as the plugin's connect skill does: the 401 names the
   protected-resource metadata, then the authorization-server metadata, dynamic registration,
   authorize with PKCE. With no session the browser is sent to sign in, and straight back with a
   code for the default 8 hours. Connecting again in that browser shows the approval page, where
   the person chooses 1 hour: the store ends the family then. The end is enforced: with its
   stored end moved into the past (psql on the hub's database), the next MCP call is refused
   with a 401 that names the metadata, and the refresh says to sign in again. The person
   connects once more, for 24 hours.
3. Add a machine. `machine_add` gives a line with no code and no sudo; it runs in the same
   throwaway home, shows a code, the person approves it on `/device`, the line finishes and the
   machine is online.
4. Desktop Commander's tools through the hub on that machine, with the person's grant
   (tests/first_connect_tools.py): files, a search session, `run`, an interactive operation at
   `awaiting_input`, processes, and the PDF, Excel and Word documents.
5. The token numbers: `get_usage_stats` reports bytes and estimated tokens for those calls, and
   `/api/v1/ops/tokens` (TOK6) shows them to the signed-in person.

Each step prints PASS or FAIL with the failing answer, and the first failure ends the run with
exit 1. The browser is the hub's pages over HTTP (cookies, forms posted from the hub's own
origin), so it runs where Playwright does not; tests/first_connect_browser.py drives the same
sign-up and approval in Chrome on Linux.

Needs DEVAGOTCHI_HUB_STORAGE_URL (an empty Postgres database) and `psql`. The install changes
nothing outside the throwaway home on Linux; on Windows and macOS it runs on a GitHub-hosted
runner only (first_connect_install.allowed). CI: the e2e job, on Linux, Windows and macOS.

    DEVAGOTCHI_HUB_STORAGE_URL=postgres://postgres@127.0.0.1:55432/journey \\
        python3 tests/first_connect.py --devagotchi target/debug/devagotchi
"""
import argparse
import base64
import glob
import hashlib
import http.cookies
import json
import os
import re
import secrets
import shutil
import subprocess
import sys
import tempfile
import time
import traceback
import urllib.parse
from pathlib import Path

import first_connect_install as setup
from first_connect_tools import SOFT_FAILURES, Failed, check, numbers, tools
from mcp_payload import payload
from operator_browser import call, free_port, wait_ready
from first_run import claim_link, claim_over_http

REDIRECT = "http://127.0.0.1:9/callback"
MACHINE = "journey"
# The code a machine shows (RFC 8628 §6.1's consonants, `XXXX-XXXX`).
USER_CODE = re.compile(r"\b([BCDFGHJKLMNPQRSTVWXZ]{4}-[BCDFGHJKLMNPQRSTVWXZ]{4})\b")
EMAIL, PASSWORD = "solo@example.test", "a journey password " + secrets.token_hex(4)
OWNER = {"first": "Solo", "last": "Traveller", "username": "solo", "email": EMAIL, "password": PASSWORD}


class Browser:
    """The person's browser, as far as the hub's pages need one: its cookies kept, forms posted
    from the hub's own origin, redirects shown rather than followed."""

    def __init__(self, hub: str):
        self.hub = hub
        self.cookies: dict[str, str] = {}

    def cookie(self) -> str:
        return "; ".join(f"{name}={value}" for name, value in self.cookies.items())

    def go(self, url: str, form: dict | None = None):
        url = self.hub + url if url.startswith("/") else url
        headers = {"Cookie": self.cookie()} if self.cookies else {}
        data = None
        if form is not None:
            data = urllib.parse.urlencode(form).encode()
            headers.update({"Origin": self.hub, "Content-Type": "application/x-www-form-urlencoded"})
        status, answer, body = call(url, data, headers)
        for value in answer.get_all("Set-Cookie") or []:
            jar = http.cookies.SimpleCookie()
            jar.load(value)
            for name, morsel in jar.items():
                if not morsel.value or morsel["max-age"] == "0":
                    self.cookies.pop(name, None)
                else:
                    self.cookies[name] = morsel.value
        return status, answer, body


class Client:
    """An AI client as the plugin connects it: registered once, then authorize, token, MCP."""

    def __init__(self, hub: str, meta: dict):
        self.hub, self.meta = hub, meta
        status, _, body = call(meta["registration_endpoint"], json.dumps({
            "client_name": "Claude", "redirect_uris": [REDIRECT],
            "grant_types": ["authorization_code", "refresh_token"], "response_types": ["code"],
            "token_endpoint_auth_method": "none"}).encode(), {"Content-Type": "application/json"})
        check(status in (200, 201), "dynamic registration (RFC 7591) gives the client an id", body)
        self.client = json.loads(body)["client_id"]
        self.token = self.refresh = self.session = None

    def authorize_url(self) -> str:
        self.verifier = secrets.token_urlsafe(48)
        challenge = base64.urlsafe_b64encode(
            hashlib.sha256(self.verifier.encode()).digest()).rstrip(b"=").decode()
        return self.meta["authorization_endpoint"] + "?" + urllib.parse.urlencode({
            "response_type": "code", "client_id": self.client, "redirect_uri": REDIRECT,
            "code_challenge": challenge, "code_challenge_method": "S256", "state": "journey",
            "scope": "mcp offline_access", "resource": f"{self.hub}/mcp"})

    def redeem(self, location: str) -> dict:
        """The code at the client's redirect, traded for tokens."""
        back = urllib.parse.parse_qs(urllib.parse.urlsplit(location).query)
        check(location.startswith(REDIRECT) and "code" in back and back.get("state") == ["journey"],
              "the browser went back to the client's redirect with a code and its state", location)
        status, _, body = call(self.meta["token_endpoint"], urllib.parse.urlencode({
            "grant_type": "authorization_code", "code": back["code"][0], "redirect_uri": REDIRECT,
            "client_id": self.client, "code_verifier": self.verifier,
            "resource": f"{self.hub}/mcp"}).encode(), {"Content-Type": "application/x-www-form-urlencoded"})
        check(status == 200, "the token endpoint trades the code and verifier for tokens", body)
        tokens = json.loads(body)
        self.token, self.refresh, self.session = tokens["access_token"], tokens.get("refresh_token"), None
        return tokens

    def post(self, message: dict):
        headers = {"Authorization": f"Bearer {self.token}", "Content-Type": "application/json",
                   "Accept": "application/json, text/event-stream"}
        if self.session:
            headers["mcp-session-id"] = self.session
        # A tool may wait for its answer (run waits up to its wait_seconds): longer than a page.
        return call(f"{self.hub}/mcp", json.dumps(message).encode(), headers, timeout=120)

    def mcp(self, method: str, params: dict) -> dict:
        if self.session is None:
            status, answer, body = self.post({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
                "protocolVersion": "2025-11-25", "capabilities": {},
                "clientInfo": {"name": "first_connect", "version": "1"}}})
            check(status == 200, "MCP initialize with the client's token", body)
            self.session = answer["mcp-session-id"]
            self.post({"jsonrpc": "2.0", "method": "notifications/initialized"})
        status, _, body = self.post({"jsonrpc": "2.0", "id": 1, "method": method, "params": params})
        if status != 200:
            raise Failed(f"{method}: HTTP {status}\n{body[:4000]}")
        for line in body.splitlines():
            if line.startswith("data:") and line[5:].strip().startswith("{"):
                body = line[5:].strip()
                break
        answer = json.loads(body)
        if "result" not in answer:
            raise Failed(f"{method}: {body[:4000]}")
        return answer["result"]

    def tool(self, name: str, arguments: dict | None = None) -> dict:
        return self.mcp("tools/call", {"name": name, "arguments": arguments or {}})


def psql_binary(given: str | None) -> str:
    """psql: as given, on PATH, in PGBIN (the Windows runners), or where Postgres's own
    packages put it (Debian's server binaries, Homebrew's postgresql@N, the Windows installer)."""
    found = [given, os.environ.get("DEVAGOTCHI_PSQL"), shutil.which("psql")]
    if os.environ.get("PGBIN"):
        found.append(str(Path(os.environ["PGBIN"]) / ("psql.exe" if setup.WINDOWS else "psql")))
    for pattern in ("/usr/lib/postgresql/*/bin/psql", "/opt/homebrew/opt/postgresql@*/bin/psql",
                    "/usr/local/opt/postgresql@*/bin/psql", "C:/Program Files/PostgreSQL/*/bin/psql.exe"):
        found += sorted(glob.glob(pattern), reverse=True)
    for path in found:
        if path and Path(path).is_file():
            return path
    raise SystemExit("first_connect.py needs psql (on PATH, in PGBIN, or --psql)")


def sql(psql: str, statement: str) -> str:
    # Options only, the database by -d: before PostgreSQL 17, psql on Windows stops reading
    # options at the first plain argument, so a URL first left -c unread and ran nothing.
    done = subprocess.run([psql, "-d", os.environ["DEVAGOTCHI_HUB_STORAGE_URL"], "-v", "ON_ERROR_STOP=1",
                           "-At", "-c", statement], capture_output=True, text=True, timeout=60,
                          stdin=subprocess.DEVNULL)
    if done.returncode != 0:
        raise Failed(f"psql: {statement}\n{done.stderr[-2000:]}")
    return done.stdout.strip()


def family_of(token: str) -> str:
    """The SQL that names the token family `token` belongs to (the store keeps its SHA-256)."""
    digest = hashlib.sha256(token.strip().encode()).hexdigest()
    return f"family = (SELECT family FROM devagotchi.oauth_tokens WHERE hash = '{digest}')"


def lasts(psql: str, token: str, hours: int) -> tuple[bool, str]:
    """Whether the session of `token`'s family lasts `hours`, as the store keeps it (to the
    few seconds between the code and its exchange), and what the store said."""
    length = sql(psql, "SELECT family_ends_at - created_at FROM devagotchi.oauth_tokens "
                       f"WHERE kind = 'access' AND {family_of(token)}")
    held = length.lstrip("-").isdigit() and abs(int(length) - hours * 3600) <= 5
    return held, f"the store's family_ends_at - created_at: {length!r}"


def step_install(args, work, env, release):
    print("== 1. install: the one line, into a throwaway home", flush=True)
    line, done, asked, held = setup.install(release, env, work)
    print(f"--- {line}: exit {done.returncode}", done.stdout[-6000:], done.stderr[-3000:], sep="\n", flush=True)
    check(done.returncode == 0, "the install line finishes", done.stderr[-3000:])
    check(not held, "nothing the line left running holds its output (an AI tool reading it is not kept waiting)",
          "a process the install started still holds the line's stdout or stderr pipe")
    archives = [p for p in asked if p.startswith("/devagotchi-")]
    check(archives and all(p.startswith(f"/devagotchi-{args.triple}.") for p in archives)
          and "/SHA256SUMS" in asked, f"it fetched this machine's archive ({args.triple}) and SHA256SUMS", asked)
    check(setup.installed(env).is_file(), "the program is installed in the person's home", setup.installed(env))
    answered = re.search(r"Check: Devagotchi answered with (\d+) tools", done.stdout)
    check(answered and int(answered.group(1)) >= 5, "setup set up the AI clients and its check answered",
          done.stdout[-3000:])


def connect(browser: Browser, ai: Client, hours: int):
    """The approval screen in a signed-in browser, `hours` chosen: the client's tokens. The
    screen is the UI's build (DEVAGOTCHI_HUB_UI); what it draws, and the form it posts, are the
    consent JSON's (`identity_consent_get`), read here as the screen reads it."""
    authorize = ai.authorize_url()
    status, _, page = browser.go(authorize)
    check(status == 200 and "<title>Connect an app</title>" in page,
          "the signed-in browser gets the approval screen", page[:600])
    query = urllib.parse.urlsplit(authorize).query
    status, _, body = browser.go(f"/api/v1/identity/consent?{query}")
    shown = json.loads(body) if status == 200 else {}
    check(shown.get("app") == "Claude" and shown.get("account"), "it asks to connect Claude as the owner", body)
    hours_offered = shown.get("session_hours", {})
    check(hours_offered.get("offered") == [1, 8, 24] and hours_offered.get("default") == 8,
          "it offers 1, 8 or 24 hours, 8 chosen", body)
    form = {field["name"]: field["value"] for field in shown["form"]["hidden"]}
    form.update({scope["field"]: "on" for scope in shown["scopes"] if scope["on"]})
    form.update({hours_offered["field"]: str(hours), shown["form"]["decision"]: shown["form"]["approve"]})
    status, answer, page = browser.go(shown["form"]["action"], form)
    check(status == 303, f"Connect with {hours} hours chosen", page)
    return ai.redeem(answer["Location"])


def step_connect(url, psql):
    print("== 2. a client connects: sign in, choose the session, its end enforced", flush=True)
    status, headers, body = call(f"{url}/mcp", b'{"jsonrpc":"2.0","id":1,"method":"initialize"}',
                                 {"Content-Type": "application/json", "Accept": "application/json, text/event-stream"})
    named = re.search(r'resource_metadata="([^"]+)"', headers.get("WWW-Authenticate", ""))
    check(status == 401 and named, "an MCP call with no token: 401 naming the protected-resource metadata", body)
    status, _, body = call(named.group(1))
    resource = json.loads(body) if status == 200 else {}
    check(resource.get("authorization_servers"), "protected-resource metadata (RFC 9728) names the hub", body)
    status, _, body = call(resource["authorization_servers"][0].rstrip("/") + "/.well-known/oauth-authorization-server")
    meta = json.loads(body) if status == 200 else {}
    check("S256" in meta.get("code_challenge_methods_supported", []) and meta.get("registration_endpoint"),
          "authorization-server metadata (RFC 8414): PKCE S256 and registration", body)
    ai = Client(url, meta)

    # No session in this browser: sign in, and straight back with a code (no approval page).
    fresh = Browser(url)
    status, answer, _ = fresh.go(ai.authorize_url())
    login = answer.get("Location", "")
    check(status == 303 and login.startswith("/auth/login?"), "with no session the browser is sent to sign in", login)
    back = urllib.parse.parse_qs(urllib.parse.urlsplit(login).query)["return_to"][0]
    status, _, page = fresh.go(login)
    check(status == 200 and 'action="/auth/password"' in page, "the sign-in page asks for an email and a password", page)
    status, answer, page = fresh.go("/auth/password", {"email": EMAIL, "password": PASSWORD, "return_to": back})
    check(status == 303 and answer["Location"] == back, "signed in with the owner's email and password", page)
    status, answer, page = fresh.go(back)
    check(status == 303, "back at authorize, the code goes at once", page)
    tokens = ai.redeem(answer["Location"])
    held, said = lasts(psql, tokens["access_token"], 8)
    check(held, "a first connect lasts the default 8 hours", f"{said}; expires_in {tokens.get('expires_in')}",
          soft=True)

    # Signed in already: the approval page, and the person chooses 1 hour.
    tokens = connect(fresh, ai, 1)
    check(tokens.get("expires_in", 0) <= 3600 and tokens.get("refresh_token"),
          "the tokens say the 1-hour end, with a refresh token", {k: v for k, v in tokens.items() if "token" not in k})
    held, said = lasts(psql, ai.token, 1)
    check(held, "the store ends this session 1 hour after it began", said, soft=True)
    who = payload(ai.tool("whoami"))
    check(who.get("owner") is True and who.get("via") == "hub", "whoami: the owner, through the hub", who)

    # The end, moved into the past: the next call is refused and the client told to sign in.
    past = int(time.time()) - 1
    sql(psql, f"UPDATE devagotchi.oauth_tokens SET family_ends_at = {past}, "
              f"expires_at = LEAST(expires_at, {past}) WHERE {family_of(ai.token)}")
    status, headers, body = ai.post({"jsonrpc": "2.0", "id": 2, "method": "tools/call",
                                     "params": {"name": "whoami", "arguments": {}}})
    check(status == 401 and "resource_metadata" in headers.get("WWW-Authenticate", ""),
          "after the session's end the next call is refused (401, sign in again)", body)
    status, _, body = call(meta["token_endpoint"], urllib.parse.urlencode({
        "grant_type": "refresh_token", "refresh_token": ai.refresh, "client_id": ai.client,
        "resource": f"{url}/mcp"}).encode(), {"Content-Type": "application/x-www-form-urlencoded"})
    check(status == 400 and "invalid_grant" in body and "sign in again" in body,
          "and no refresh carries it past the end: the client is told to sign in again", body)

    connect(fresh, ai, 24)
    held, said = lasts(psql, ai.token, 24)
    check(held, "connected again, for 24 hours", said, soft=True)
    return ai, fresh


def step_machine(url, env, work, ai, browser):
    print("== 3. add a machine: the code-free line, approved in the browser", flush=True)
    added = ai.tool("machine_add", {"name": MACHINE})
    result = payload(added)
    check(not added.get("isError"), "machine_add answers", result)
    line = result["windows"] if setup.WINDOWS else result["linux"]
    expected = f"irm {url}/add/{MACHINE}.ps1 | iex" if setup.WINDOWS else f"curl -fsSL {url}/add/{MACHINE} | sh"
    check(line == expected and "dvg-" not in line and "sudo" not in line and result.get("approve") == f"{url}/device",
          "its line for this system carries no code and no sudo; approval is on /device", result)
    machine = setup.Running(setup.shell(line, work, "add-line"), env)
    code = machine.first(USER_CODE, 600)
    check(code, "the line installs and the machine shows a code to approve", machine.text()[-4000:])
    status, _, page = browser.go(f"/device?code={code}")
    check(status == 200 and f"Add {MACHINE}?" in page and code in page, "the device page asks to add it", page)
    status, answer, page = browser.go("/device", {"code": code, "decision": "approve"})
    if status == 303:
        status, _, page = browser.go(answer["Location"])
    check(status == 200 and f"{MACHINE} is approved" in page, "approved in the browser", page)
    try:
        finished = machine.process.wait(timeout=600)
    except subprocess.TimeoutExpired:
        finished = None
    print(machine.text()[-6000:], flush=True)
    check(finished == 0, "the line finished once approved", machine.text()[-4000:])
    listed = []
    for _ in range(120):
        listed = payload(ai.tool("machines")).get("machines", [])
        if any(m.get("name") == MACHINE and m.get("status") == "online" for m in listed):
            break
        time.sleep(0.5)
    check(any(m.get("name") == MACHINE and m.get("status") == "online" for m in listed),
          f"{MACHINE} is online", listed)


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--devagotchi", required=True, type=Path, help="the built binary")
    parser.add_argument("--psql", help="psql, when it is not found by itself")
    parser.add_argument("--keep", action="store_true", help="keep the work directory")
    args = parser.parse_args()
    binary = args.devagotchi.resolve()
    if not binary.is_file():
        sys.exit(f"missing binary: {binary}")
    if not os.environ.get("DEVAGOTCHI_HUB_STORAGE_URL", "").startswith(("postgres://", "postgresql://")):
        sys.exit("set DEVAGOTCHI_HUB_STORAGE_URL to an empty Postgres database for this journey's hub")
    refused = setup.allowed()
    if refused:
        sys.exit(f"first_connect.py: {refused}")
    psql = psql_binary(args.psql)
    # On macOS under /tmp: the throwaway home holds the broker's Unix socket, and a path under
    # macOS's temporary folder (/var/folders/...) is past the 104 bytes a socket path may be.
    work = Path(tempfile.mkdtemp(prefix="journey-", dir="/tmp" if setup.MACOS else None)).resolve()
    args.triple, release, hub_files = setup.stage(work, binary)
    env = setup.home_env(work)
    processes, ok = [], False
    try:
        step_install(args, work, env, release)
        port = free_port()
        url = f"http://localhost:{port}"
        state, config = work / "hub-state", work / "hub.json"
        config.write_text(json.dumps({
            "listen": f"127.0.0.1:{port}", "public_url": url, "auth": {"mode": "hub"},
            "tenancy": {"mode": "single"}, "downloads": str(hub_files),
            # This build is the one it hands out: no machine updates itself here.
            "machines": {"auto_update": False}, "brokers": [], "grants": []}))
        hub = subprocess.Popen([str(binary), "hub", "serve", "--state-dir", str(state), "--config", str(config)],
                               stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=open(work / "hub.log", "w"))
        processes.append(hub)
        wait_ready(url, hub, work / "hub.log")
        link = claim_link([str(binary), "hub", "claim-link", "--state-dir", str(state), "--config", str(config)])
        check(link.startswith(f"{url}/claim#"), "`devagotchi hub claim-link` gives the claim link", link)
        owner = claim_over_http(link, OWNER, "the built-in spare key " + secrets.token_hex(4))
        status, _, body = call(url + "/api/v1/identity/session", headers={"Cookie": owner})
        seen = json.loads(body) if status == 200 else {}
        check(seen.get("signed_in") and not seen.get("builtin") and not seen.get("needs_profile"),
              "the owner claims the hub: the built-in account's password, then their own account, signed in as it", body)
        ai, browser = step_connect(url, psql)
        step_machine(url, env, work, ai, browser)
        tools(ai, browser, MACHINE)
        numbers(ai, browser, url)
        ok = not SOFT_FAILURES
        for what in SOFT_FAILURES:
            print(f"FAIL {what} (above; the journey went on)", flush=True)
    except Failed as failure:
        print(f"FAIL {failure}", flush=True)
    except Exception:
        print(f"FAIL {traceback.format_exc()}", flush=True)
    finally:
        for process in reversed(processes):
            process.terminate()
            try:
                process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                process.kill()
        if not ok and (work / "hub.log").exists():
            print("--- hub log (tail)", (work / "hub.log").read_text(errors="replace")[-4000:], sep="\n")
        if not ok:
            # The machine's own logs (broker, link) in the throwaway home: what it did, and when;
            # and every JSON-lines log the journey's processes wrote (hops and timings per call).
            logs = sorted((work / "home").rglob("*.log")) + sorted(work.rglob("*.jsonl"))
            for log in logs[:12]:
                print(f"--- {log.relative_to(work)} (tail)", log.read_text(errors="replace")[-6000:],
                      sep="\n", flush=True)
        setup.uninstall(env, work)
        if args.keep:
            print(f"kept {work}")
        else:
            time.sleep(0.5)
            shutil.rmtree(work, ignore_errors=True)
    print("FIRST CONNECT JOURNEY PASSED" if ok else "FIRST CONNECT JOURNEY FAILED", flush=True)
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
