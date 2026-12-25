#!/usr/bin/env python3
"""The Devagotchi plugins, installed from this repository's marketplaces and connected by the real
clients, for every address a person may give (POA&M 100; plugins plan G7).

Two hubs on PostgreSQL, each behind a recording front at the address people use:

- the commercial edition (`tenancy.mode multi`) with names of its own, as devagotchi.com runs:
  the site `hub.localhost`, the app `app.hub.localhost`, sign-in `auth.hub.localhost`, AI apps
  `mcp.hub.localhost`.
  No DNS is needed: every client is given the front as its HTTP proxy, and the front sends each
  of those names to the hub with its own `Host`;
- a self-hosted hub (`tenancy.mode single`) at `http://127.0.0.1:<port>`, claimed by its owner as
  ADR 0020 has it (the link `devagotchi hub claim-link` prints, the built-in account's password,
  then their own account, whose email and password they sign in with).

For each client binary found (`claude`, `codex`; `--claude`, `--codex` name others) and each
address form (the site, `app.`, `mcp.` and the IP:port of the commercial hub; the IP:port of the
self-hosted one), in a throwaway home of its own (`CLAUDE_CONFIG_DIR`, `CODEX_HOME`; never the
person's):

1. The marketplace is added from this checkout and the `devagotchi` plugin installed from it,
   Claude Code given the address as the person typed it at install.
2. The connect skill's step 3: the address's `/.well-known/devagotchi.json` says which edition it
   is (`cloud` or `self-hosted`, printed in the skill's plain words) and its MCP address (`mcp`).
   The client is set to that address, as the skill sets it (`claude plugin configure
   --values-stdin`; Codex's `[mcp_servers.devagotchi]` with the plugin's version header).
   Whether `<given>/mcp` itself answers, naming its own host, is checked and printed: a client
   given that address directly connects only where it does, and where it does on another name
   than the stated one, Claude Code is connected again with the address as given, no discovery.
3. Sign-in: the client's own OAuth (discovery, dynamic registration, PKCE), started by
   `claude mcp login --no-browser` or `codex mcp login --no-browser` in a terminal of its own
   (tests/pty_run.py); the person signs in in the browser (the hub's own pages over HTTP, a fresh
   sign-in, so the code comes back at once) and pastes the address the browser was sent to.
4. Tools: Claude Code lists the hub's tools to its model and calls `whoami`, `machines` (the
   machines skill's first call), `board_bind` and `board_prime` (the agenticff skill's start),
   its model a scripted stand-in (tests/fake_anthropic.py, `ANTHROPIC_BASE_URL`). Codex's app
   server lists the tools with the stored token and calls the same four.
5. Provenance: the front saw which client connected (its User-Agent and MCP `clientInfo`) and
   the plugin's `X-Devagotchi-Plugin` version; the hub lists the connection under the client's
   registered name (`/api/v1/identity/apps`). Every client on the commercial hub is one account.

The two databases must be empty (a database holds one hub). Each step prints PASS or FAIL; the
first failure ends the run with exit 1. `--receipt FILE`
writes what ran, with versions; codes, verifiers, state and tokens are never printed or written.

    DEVAGOTCHI_HUB_STORAGE_URL=postgres://postgres@127.0.0.1:56432/plugins_cloud \\
    DEVAGOTCHI_HUB_SELF_STORAGE_URL=postgres://postgres@127.0.0.1:56432/plugins_self \\
        python tests/plugins_connect.py --devagotchi target/debug/devagotchi
"""

import argparse
import http.client
import json
import os
import platform
import re
import secrets
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import traceback
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime, timezone
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
sys.path.insert(0, str(HERE))
from fake_anthropic import FakeAnthropic, Script, Step  # noqa: E402
from mcp_payload import payload  # noqa: E402
from first_run import claim_link, claim_over_http  # noqa: E402
from pty_run import Terminal  # noqa: E402

# Names under .localhost: a hub takes plain http on them (browsers treat them as loopback);
# no resolver is asked, since every client reaches them through the front as its proxy.
DOMAIN = "hub.localhost"
PLUGIN = "devagotchi@devagotchi"
SERVER = "plugin:devagotchi:devagotchi"
PREFIX = "mcp__plugin_devagotchi_devagotchi__"
TOOLS = ("whoami", "machines", "board_bind", "board_prime")
PROJECT = "plugins-e2e"
BROWSER_AGENT = "plugins_connect browser"
PROBE_AGENT = "plugins_connect probe"
AUTHORIZE = re.compile(r"https?://[^\s\"'<>]+?/oauth/authorize\?[^\s\"'<>]+")
# What the connect skill tells the person for each edition (services/clients/plugins/devagotchi/skills/connect).
EDITION_WORDS = {
    "cloud": "the hosted Devagotchi service",
    "self-hosted": "a self-hosted hub",
}
HOP = {"connection", "keep-alive", "transfer-encoding", "proxy-connection", "upgrade", "te",
       "proxy-authorization", "host"}


class Failed(Exception):
    pass


STEPS: list = []


def check(ok, what: str, detail="") -> None:
    if not ok:
        raise Failed(f"{what}\n{str(detail)[:4000]}")
    STEPS.append(what)
    print(f"PASS {what}", flush=True)


def note(what: str) -> None:
    STEPS.append("NOTE " + what)
    print(f"NOTE {what}", flush=True)


def redact(text: str) -> str:
    """Query values that could be secrets (codes, state, challenges, verifiers) as `...`."""
    return re.sub(r"((?:code|state|code_challenge|code_verifier|access_token|refresh_token)=)[^&\s\"']+",
                  r"\1...", text)


def named(host: str | None) -> bool:
    return bool(host) and (host == DOMAIN or host.endswith("." + DOMAIN))


class QuietServer(ThreadingHTTPServer):
    """A client that hangs up mid-request is not this test's failure: no traceback for it."""

    daemon_threads = True

    def handle_error(self, request, client_address):
        if not isinstance(sys.exc_info()[1], (ConnectionError, TimeoutError)):
            super().handle_error(request, client_address)


class Front:
    """In front of a hub at the address people use: the hub's answers relayed (a reverse proxy)
    and, for absolute-form requests to the commercial hub's names, the HTTP proxy every client is
    given. Every request is kept: the name it came on, the client, the plugin's headers and the
    MCP `clientInfo`."""

    def __init__(self, upstream: int):
        self.upstream = upstream
        self.label = "setup"
        self.entries: list[dict] = []
        front = self

        class Handler(BaseHTTPRequestHandler):
            protocol_version = "HTTP/1.1"

            def log_message(self, *args):
                pass

            def do_ANY(self):
                front.forward(self)

            do_GET = do_POST = do_DELETE = do_OPTIONS = do_PUT = do_PATCH = do_ANY

        self.server = QuietServer(("127.0.0.1", 0), Handler)
        self.port = self.server.server_address[1]
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    def forward(self, handler: BaseHTTPRequestHandler) -> None:
        length = int(handler.headers.get("Content-Length") or 0)
        body = handler.rfile.read(length) if length else b""
        target, host = handler.path, handler.headers.get("Host", "")
        if target.startswith("http://"):
            parts = urllib.parse.urlsplit(target)
            if not named(parts.hostname):
                handler.send_error(502, "this proxy only reaches the test hub's names")
                return
            host = parts.netloc
            target = (parts.path or "/") + (f"?{parts.query}" if parts.query else "")
        headers = {k: v for k, v in handler.headers.items() if k.lower() not in HOP}
        headers["Host"] = host
        upstream = http.client.HTTPConnection("127.0.0.1", self.upstream, timeout=300)
        try:
            upstream.request(handler.command, target, body or None, headers)
            answer = upstream.getresponse()
        except OSError:
            handler.send_error(502)
            return
        sse = "text/event-stream" in (answer.getheader("Content-Type") or "")
        content = b"" if sse else answer.read()
        self.record(handler, host, target, body, answer)
        handler.send_response(answer.status, answer.reason)
        for key, value in answer.getheaders():
            if key.lower() not in HOP and key.lower() != "content-length":
                handler.send_header(key, value)
        if sse:
            handler.send_header("Connection", "close")
            handler.end_headers()
            try:
                while chunk := answer.read1(65536):
                    handler.wfile.write(chunk)
                    handler.wfile.flush()
            except (OSError, ValueError, http.client.HTTPException):
                pass  # either side ended the stream
            handler.close_connection = True
        else:
            handler.send_header("Content-Length", str(len(content)))
            handler.end_headers()
            handler.wfile.write(content)
        upstream.close()

    def record(self, handler, host: str, target: str, body: bytes, answer) -> None:
        agent = handler.headers.get("User-Agent", "")
        path = target.split("?")[0]
        entry = {"client": {BROWSER_AGENT: "browser", PROBE_AGENT: "probe"}.get(agent, self.label),
                 "host": host.split(":")[0], "method": handler.command, "path": path,
                 "status": answer.status, "agent": agent[:80]}
        for name in ("X-Devagotchi-Seat", "X-Devagotchi-Plugin"):
            if handler.headers.get(name):
                entry[name.lower()] = handler.headers[name]
        if handler.headers.get("Authorization"):
            entry["authorization"] = handler.headers["Authorization"].split(" ")[0]
        if path == "/mcp" and body:
            try:
                sent = json.loads(body)
            except ValueError:
                sent = None
            for call in sent if isinstance(sent, list) else [sent]:
                if not isinstance(call, dict):
                    continue
                params = call.get("params") or {}
                info = params.get("clientInfo") or (params.get("_meta") or {}).get(
                    "io.modelcontextprotocol/clientInfo")
                if info:
                    entry["client_info"] = {k: info.get(k) for k in ("name", "version")}
                entry.setdefault("mcp", []).append(call.get("method", "response"))
        if answer.getheader("Location"):
            entry["location"] = redact(answer.getheader("Location"))
        self.entries.append(entry)


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


def request(proxy: int, url: str, data: bytes | None = None, headers: dict | None = None):
    """One HTTP request, redirects shown, not followed; the commercial hub's names through its
    front (`proxy`), everything else direct. (status, headers, body); status 0 when unreachable."""
    parts = urllib.parse.urlsplit(url)
    headers = {"User-Agent": PROBE_AGENT, **(headers or {})}
    via = {"http": f"http://127.0.0.1:{proxy}"} if named(parts.hostname) else {}
    opener = urllib.request.build_opener(urllib.request.ProxyHandler(via), NoRedirect)
    try:
        with opener.open(urllib.request.Request(url, data=data, headers=headers), timeout=30) as answer:
            return answer.status, answer.headers, answer.read().decode(errors="replace")
    except urllib.error.HTTPError as refused:
        return refused.code, refused.headers, refused.read().decode(errors="replace")
    except OSError as failed:
        return 0, http.client.HTTPMessage(), str(failed)


class Browser:
    """The person's browser on the hub's own pages: cookies by host (or the domain a cookie
    names), forms posted from the page's own origin, redirects shown, not followed."""

    def __init__(self, proxy: int):
        self.proxy = proxy
        self.jar: dict[tuple[str, bool, str], str] = {}

    def cookies_for(self, host: str) -> str:
        sent = [f"{name}={value}" for (where, domain, name), value in self.jar.items()
                if host == where or (domain and host.endswith("." + where))]
        return "; ".join(sent)

    def go(self, url: str, form: dict | None = None):
        parts = urllib.parse.urlsplit(url)
        headers = {"User-Agent": BROWSER_AGENT}
        if cookie := self.cookies_for(parts.hostname):
            headers["Cookie"] = cookie
        data = None
        if form is not None:
            data = urllib.parse.urlencode(form).encode()
            headers.update({"Origin": f"{parts.scheme}://{parts.netloc}",
                            "Content-Type": "application/x-www-form-urlencoded"})
        status, got, body = request(self.proxy, url, data, headers)
        for value in got.get_all("Set-Cookie") or []:
            self.keep(parts.hostname, value)
        return status, got, body

    def keep(self, host: str, value: str) -> None:
        pair, *attributes = [part.strip() for part in value.split(";")]
        name, _, cookie = pair.partition("=")
        domain = next((a.split("=", 1)[1].lstrip(".").lower() for a in attributes
                       if a.lower().startswith("domain=")), None)
        gone = any(a.lower() == "max-age=0" for a in attributes) or not cookie
        key = (domain or host, domain is not None, name)
        if gone:
            self.jar.pop(key, None)
        else:
            self.jar[key] = cookie


class Person:
    """Who signs in: an email and a password; `new` until their first sign-up on that hub."""

    def __init__(self, email: str, new: bool):
        self.email, self.password, self.new = email, "plugins " + secrets.token_hex(8), new


def sign_in(proxy: int, authorize: str, person: Person) -> str:
    """The person's side of one connection, in a browser with no session: sent to sign in, they
    sign in (or up), and come straight back with a code. Returns the address the browser was
    sent to (the client's callback), not visited: the client takes it pasted."""
    browser = Browser(proxy)
    status, headers, body = browser.go(authorize)
    login = urllib.parse.urljoin(authorize, headers.get("Location", ""))
    check(status in (302, 303) and "/auth/login?" in login,
          "with no session the browser is sent to sign in", f"{status} {redact(login)}\n{body[:600]}")
    back = urllib.parse.parse_qs(urllib.parse.urlsplit(login).query)["return_to"][0]
    status, _, page = browser.go(login)
    check(status == 200 and 'action="/auth/password' in page,
          "the sign-in page asks for an email and a password", page[:600])
    action = "/auth/password/new" if person.new else "/auth/password"
    status, headers, page = browser.go(urllib.parse.urljoin(login, action),
                                       {"email": person.email, "password": person.password, "return_to": back})
    check(status == 303 and headers.get("Location") == back,
          "signed up with an email and a password" if person.new else "signed in with the email and password",
          f"{status} {redact(headers.get('Location', ''))}\n{page[:800]}")
    person.new = False
    status, headers, page = browser.go(urllib.parse.urljoin(login, back))
    callback = headers.get("Location", "")
    check(status == 303 and "code=" in callback and callback.startswith(("http://localhost", "http://127.0.0.1")),
          "back at authorize, the code goes to the client's callback at once", f"{status} {redact(callback)}\n{page[:600]}")
    return callback


def discover(given: str, proxy: int) -> dict:
    """The connect skill's step 3: which hub this is, and its MCP address."""
    status, _, body = request(proxy, given.rstrip("/") + "/.well-known/devagotchi.json")
    card = json.loads(body) if status == 200 else {}
    check(card.get("schema") == "devagotchi.hub/v1" and card.get("mcp", "").endswith("/mcp"),
          f"{given}/.well-known/devagotchi.json names the hub and its MCP address", f"{status} {body[:600]}")
    words = EDITION_WORDS.get(card.get("edition"))
    check(words, f"it says which edition it is ({card.get('edition')})", card)
    print(f"      the connect skill says: you reached {words}; its AI address is {card['mcp']}", flush=True)
    return card


def direct(given: str, proxy: int) -> dict:
    """Whether `<given>/mcp` answers on that name, naming that name as its resource: what a client
    given the address itself, with no discovery, needs."""
    found = {"given": given}
    status, headers, _ = request(
        proxy, given.rstrip("/") + "/mcp", b'{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}',
        {"Content-Type": "application/json", "Accept": "application/json, text/event-stream"})
    found["status"] = status
    if status in (301, 302, 303, 307, 308):
        found["sent_to"] = headers.get("Location")
        found["answers_here"] = False
        return found
    metadata = re.search(r'resource_metadata="([^"]+)"', headers.get("WWW-Authenticate", "") if headers else "")
    if status == 401 and metadata:
        got, _, body = request(proxy, metadata.group(1))
        resource = (json.loads(body) if got == 200 else {}).get("resource", "")
        found["resource"] = resource
        found["answers_here"] = resource.rstrip("/") in (given.rstrip("/") + "/mcp", given.rstrip("/"))
    else:
        found["answers_here"] = False
    return found


def run(argv: list, env: dict, cwd: Path, what: str, stdin: str | None = None, seconds: float = 180):
    done = subprocess.run(argv, env=env, cwd=cwd, input=stdin, capture_output=True, text=True,
                          timeout=seconds, stdin=None if stdin is not None else subprocess.DEVNULL,
                          encoding="utf-8", errors="replace")
    check(done.returncode == 0, what, redact(f"exit {done.returncode}\n{done.stdout[-3000:]}\n{done.stderr[-3000:]}"))
    return done.stdout


def clean_env(drop: tuple) -> dict:
    proxies = {"http_proxy", "https_proxy", "all_proxy", "no_proxy"}
    return {k: v for k, v in os.environ.items() if not k.startswith(drop) and k.lower() not in proxies}


def proxied(env: dict, proxy: int) -> dict:
    url = f"http://127.0.0.1:{proxy}"
    env.update({"HTTP_PROXY": url, "http_proxy": url, "NO_PROXY": "127.0.0.1", "no_proxy": "127.0.0.1", "NO_COLOR": "1"})
    return env


def login(argv: list, env: dict, cwd: Path, proxy: int, person: Person, client: str) -> None:
    """`<client> mcp login --no-browser` in a terminal: the URL it prints, the person signing in,
    the callback address pasted back, and its exit."""
    with Terminal(argv, env, cwd=str(cwd)) as term:
        found = term.wait_for(AUTHORIZE, 90)
        check(found, f"{client} mcp login prints the authorization URL (after discovery and registration)",
              redact(term.text()[-3000:]))
        authorize = found.group(0)
        query = urllib.parse.parse_qs(urllib.parse.urlsplit(authorize).query)
        check(query.get("code_challenge_method") == ["S256"] and query.get("client_id") and query.get("resource"),
              f"{client} asks with PKCE S256, its registered client and the resource",
              {k: v for k, v in query.items() if k in ("client_id", "resource", "scope", "redirect_uri")})
        callback = sign_in(proxy, authorize, person)
        time.sleep(0.5)
        term.send(callback + "\r")
        code = term.wait(90)
        check(code == 0, f"{client} takes the pasted callback and stores its token (exit 0)",
              f"exit {code}\n" + redact(term.text()[-3000:]))


class Hub:
    def __init__(self, name: str, binary: Path, work: Path, storage: str, extra: dict, public: str | None):
        self.name, self.work = name, work
        work.mkdir(parents=True)
        port = free_port()
        self.front = Front(port)
        self.url = public.format(front=self.front.port) if public else f"http://127.0.0.1:{self.front.port}"
        self.config = work / "hub.json"
        self.config.write_text(json.dumps({
            "listen": f"127.0.0.1:{port}", "public_url": self.url, "auth": {"mode": "hub"},
            "storage": {"url": storage}, "brokers": [], "grants": [],
            # Account boards, as the deployed hub has them (deploy/compose/compose.yaml).
            "account_boards": {}, "machines": {"auto_update": False}, **extra}))
        env = clean_env(("DEVAGOTCHI_HUB_",))
        self.log = work / "hub.log"
        self.binary = binary
        self.process = subprocess.Popen([str(binary), "hub", "serve", "--state-dir", str(work / "state"),
                                         "--config", str(self.config)], stdin=subprocess.DEVNULL,
                                        stdout=subprocess.DEVNULL, stderr=open(self.log, "w"), env=env)
        deadline = time.time() + 60
        while time.time() < deadline:
            if self.process.poll() is not None:
                raise Failed(f"the {name} hub exited:\n{self.log.read_text(errors='replace')[-3000:]}")
            status, _, _ = request(self.front.port, f"http://127.0.0.1:{self.front.port}/healthz")
            if status == 200:
                return
            time.sleep(0.2)
        raise Failed(f"the {name} hub did not answer /healthz")

    def stop(self) -> None:
        if self.process.poll() is None:
            self.process.terminate()
            try:
                self.process.wait(timeout=10)
            except subprocess.TimeoutExpired:
                self.process.kill()


def free_port() -> int:
    import socket
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        return s.getsockname()[1]


def claim(hub: Hub, person: Person) -> None:
    """The self-hosted hub's owner claims it from the link `devagotchi hub claim-link` prints, with
    the claim page's own calls: the built-in account's password, then their own account, with the
    email and password they sign in with from then on (ADR 0020)."""
    link = claim_link([str(hub.binary), "hub", "claim-link", "--state-dir", str(hub.work / "state"),
                       "--config", str(hub.config)], env=clean_env(("DEVAGOTCHI_HUB_",)))
    check(link.startswith(hub.url + "/claim#"), "`devagotchi hub claim-link` gives the self-hosted hub's claim link",
          link.split("#", 1)[0])
    owner = {"first": "Owner", "last": "Example", "username": "self-hosted-owner", "email": person.email,
             "password": person.password}
    cookie = claim_over_http(link, owner, "the built-in spare key " + secrets.token_hex(4), hub=hub.url)
    status, _, body = request(hub.front.port, hub.url + "/api/v1/identity/session", headers={"Cookie": cookie})
    seen = json.loads(body) if status == 200 else {}
    check(seen.get("signed_in") and not seen.get("builtin") and not seen.get("needs_profile"),
          "the owner claims the self-hosted hub: the built-in account's password, then their own account", body[:800])
    person.new = False


def first_json(text: str) -> dict:
    """The JSON a tool answered with: its first text block (a note for the caller may follow)."""
    try:
        found, _ = json.JSONDecoder().raw_decode(text.lstrip())
    except ValueError:
        return {}
    return found if isinstance(found, dict) else {}


def board_project(script: Script) -> dict:
    who = first_json(script.result(PREFIX + "whoami")["text"])
    return {"project": (who.get("boards") or [PROJECT])[0]}


class Run:
    """One client, one address, its own throwaway home."""

    def __init__(self, ctx, client: str, form: str, hub: Hub, given: str, person: Person, as_given: bool = False):
        self.ctx, self.client, self.form, self.hub, self.given, self.person = ctx, client, form, hub, given, person
        # True: the client keeps the address as given, with no discovery (once the hub answers
        # its AI address on every name, naming that name).
        self.as_given = as_given
        self.home = ctx.work / f"{client}-{form}"
        self.home.mkdir()
        self.proxy = ctx.proxy
        self.result: dict = {"client": client, "form": form, "given": given}

    def tool_checks(self, results: dict) -> None:
        """What the four calls answered, as the person's account on this hub."""
        who = results["whoami"]
        check(who.get("via") == "hub" and who.get("subject"),
              f"{self.client} ({self.form}): whoami answers as the person, through the hub's own token", who)
        machines = results["machines"]
        check(isinstance(machines.get("machines"), list), f"{self.client} ({self.form}): machines answers", machines)
        bound = results["board_bind"]
        check(PROJECT in (bound.get("boards") or []) or bound.get("created") is not None,
              f"{self.client} ({self.form}): board_bind gives the account its board", bound)
        prime = results["board_prime"]
        check(isinstance(prime, dict) and not prime.get("code") and "ready" in prime,
              f"{self.client} ({self.form}): board_prime starts a board session", prime)
        self.result["subject"] = who.get("subject")
        self.result["tenant"] = who.get("tenant")
        self.ctx.subjects.setdefault(self.hub.name, set()).add(who.get("subject"))

    def claude(self) -> None:
        claude, cwd = self.ctx.claude, self.ctx.work
        env = proxied(clean_env(("ANTHROPIC_", "CLAUDE_")), self.proxy)
        env.update({"CLAUDE_CONFIG_DIR": str(self.home), "ANTHROPIC_BASE_URL": self.ctx.fake.url,
                    "ANTHROPIC_API_KEY": "fake-model-in-this-test", "ENABLE_TOOL_SEARCH": "false",
                    "CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC": "1", "DISABLE_AUTOUPDATER": "1"})
        self.hub.front.label = f"claude {self.form}"
        run([claude, "plugin", "marketplace", "add", str(ROOT)], env, cwd,
            f"claude ({self.form}): the marketplace is added from this checkout")
        run([claude, "plugin", "install", PLUGIN, "--config", f"hub_url={self.given}"], env, cwd,
            f"claude ({self.form}): {PLUGIN} installs, given {self.given} as the hub address")
        details = run([claude, "plugin", "details", PLUGIN], env, cwd, f"claude ({self.form}): plugin details")
        check(all(skill in details for skill in ("connect", "machines", "agenticff")),
              f"claude ({self.form}): the plugin brings the connect, machines and agenticff skills", details[-1500:])
        card = discover(self.given, self.proxy)
        self.result.update(edition=card["edition"], mcp=card["mcp"], direct=direct(self.given, self.proxy))
        origin = card["mcp"].removesuffix("/mcp")
        if self.as_given:
            origin = self.given.rstrip("/")
        elif origin != self.given.rstrip("/"):
            run([claude, "plugin", "configure", PLUGIN, "--values-stdin"], env, cwd,
                f"claude ({self.form}): the connect skill sets the hub address to {origin}",
                stdin=json.dumps({"hub_url": origin}))
        shown = run([claude, "mcp", "get", SERVER], env, cwd, f"claude ({self.form}): claude mcp get {SERVER}")
        check(origin + "/mcp" in shown, f"claude ({self.form}): the plugin's connector is {origin}/mcp",
              redact(shown[-1500:]))
        login([claude, "mcp", "login", SERVER, "--no-browser"], env, cwd, self.proxy, self.person, "claude")
        script = Script(PREFIX, [Step(PREFIX + "whoami"), Step(PREFIX + "machines"),
                                 Step(PREFIX + "board_bind", board_project),
                                 Step(PREFIX + "board_prime", board_project), Step(text="Done.")])
        self.ctx.fake.script = script
        allowed = ",".join(PREFIX + tool for tool in TOOLS)
        out = run([claude, "-p", "Check my Devagotchi hub and start my board.", "--output-format", "stream-json",
                   "--verbose", "--allowedTools", allowed], env, cwd, f"claude ({self.form}): a session runs")
        init = next((json.loads(line) for line in out.splitlines()
                     if line.startswith("{") and '"subtype":"init"' in line.replace(" ", "")), {})
        status = next((s.get("status") for s in init.get("mcp_servers", []) if s.get("name") == SERVER), None)
        check(status == "connected", f"claude ({self.form}): the session starts with {SERVER} connected",
              init.get("mcp_servers"))
        offered = [name.removeprefix(PREFIX) for name in script.offered if name.startswith(PREFIX)]
        check(set(TOOLS) <= set(offered) and len(offered) > 20,
              f"claude ({self.form}): Claude Code lists the hub's tools to its model ({len(offered)})", offered)
        results = {}
        for tool in TOOLS:
            got = script.result(PREFIX + tool)
            check(got["is_error"] is False and got["text"],
                  f"claude ({self.form}): Claude Code called {tool} through the plugin", got)
            results[tool] = first_json(got["text"])
        self.tool_checks(results)
        self.provenance("claude")

    def codex(self) -> None:
        codex, cwd = self.ctx.codex, self.ctx.work
        (self.home / "config.toml").write_text('mcp_oauth_credentials_store = "file"\n')
        env = proxied(clean_env(("OPENAI_", "CODEX_")), self.proxy)
        env["CODEX_HOME"] = str(self.home)
        self.hub.front.label = f"codex {self.form}"
        run([codex, "plugin", "marketplace", "add", str(ROOT)], env, cwd,
            f"codex ({self.form}): the marketplace is added from this checkout")
        run([codex, "plugin", "add", PLUGIN], env, cwd, f"codex ({self.form}): {PLUGIN} installs")
        listed = run([codex, "plugin", "list"], env, cwd, f"codex ({self.form}): codex plugin list")
        check("devagotchi" in listed, f"codex ({self.form}): the plugin is listed as installed", listed[-1500:])
        card = discover(self.given, self.proxy)
        self.result.update(edition=card["edition"], mcp=card["mcp"], direct=direct(self.given, self.proxy))
        # The connect skill's Codex step: the server at the address the hub states, saying the plugin's
        # version (what `codex mcp add --url` writes, with the header Codex's config takes).
        with (self.home / "config.toml").open("a", encoding="utf-8") as config:
            config.write(f'\n[mcp_servers.devagotchi]\nurl = "{card["mcp"]}"\n{self.ctx.codex_header}\n')
        login([codex, "mcp", "login", "devagotchi", "--no-browser"], env, cwd, self.proxy, self.person, "codex")
        listed = run([codex, "mcp", "list", "--json"], env, cwd, f"codex ({self.form}): codex mcp list --json")
        entry = next((s for s in json.loads(listed) if s.get("name") == "devagotchi"), {})
        check(entry, f"codex ({self.form}): codex mcp list shows devagotchi",
              {k: v for k, v in entry.items() if k in ("name", "auth_status", "enabled")})
        results = codex_calls(codex, env, cwd, self.form)
        self.tool_checks(results)
        self.provenance("codex")

    def provenance(self, client: str) -> None:
        """What the hub was told about who connected, from the front's record of this run."""
        mine = [e for e in self.hub.front.entries if e["client"] == f"{client} {self.form}" and e["path"] == "/mcp"]
        infos = {json.dumps(e["client_info"], sort_keys=True) for e in mine if e.get("client_info")}
        plugin = {e.get("x-devagotchi-plugin") for e in mine if e.get("authorization") == "Bearer"}
        check(infos, f"{client} ({self.form}): its MCP clientInfo names the client", sorted(infos))
        check(plugin == {self.ctx.version},
              f"{client} ({self.form}): every signed-in call says the plugin's version ({self.ctx.version})", plugin)
        hosts = sorted({e["host"] for e in mine})
        self.result.update(client_info=sorted(infos), plugin=sorted(p for p in plugin if p), mcp_hosts=hosts,
                           seat=sorted({e.get("x-devagotchi-seat") for e in mine if e.get("x-devagotchi-seat")}))


def codex_calls(codex: str, env: dict, cwd: Path, form: str) -> dict:
    """Codex's app server: the hub's tools listed with the stored token, then the four calls."""
    process = subprocess.Popen([codex, "app-server"], stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                               stderr=subprocess.DEVNULL, text=True, env=env, cwd=cwd, encoding="utf-8")
    counter = [0]

    def call(method: str, params: dict, seconds: float = 90):
        counter[0] += 1
        ident = counter[0]
        process.stdin.write(json.dumps({"id": ident, "method": method, "params": params}) + "\n")
        process.stdin.flush()
        deadline = time.time() + seconds
        while time.time() < deadline:
            line = process.stdout.readline()
            if not line:
                raise Failed(f"codex app-server exited during {method}")
            message = json.loads(line)
            if message.get("id") == ident and "method" not in message:
                if "error" in message:
                    raise Failed(f"codex app-server {method}: {message['error']}")
                return message["result"]
        raise Failed(f"codex app-server did not answer {method}")

    try:
        call("initialize", {"clientInfo": {"name": "plugins_connect", "version": "1"}})
        process.stdin.write(json.dumps({"method": "initialized"}) + "\n")
        process.stdin.flush()
        status = call("mcpServerStatus/list", {"serverName": "devagotchi"})
        server = next((s for s in status.get("data", []) if s.get("name") == "devagotchi"), {})
        tools = sorted(server.get("tools") or {})
        check(set(TOOLS) <= set(tools) and len(tools) > 20,
              f"codex ({form}): the app server lists the hub's tools with the stored token ({len(tools)})",
              {"tools": tools[:40], "auth": server.get("authStatus")})
        thread = call("thread/start", {})["thread"]["id"]
        results = {}
        for tool in TOOLS:
            arguments = {"project": PROJECT} if tool.startswith("board_") else {}
            if tool == "board_prime":
                arguments = {"project": (results["whoami"].get("boards") or [PROJECT])[0]}
            got = call("mcpServer/tool/call", {"server": "devagotchi", "threadId": thread, "tool": tool,
                                               "arguments": arguments})
            check(not got.get("isError"), f"codex ({form}): Codex called {tool} through the hub", got)
            results[tool] = payload(got)
        return results
    finally:
        process.kill()
        process.wait(timeout=10)


class Context:
    def __init__(self, args, work: Path):
        self.work, self.args = work, args
        self.claude, self.codex = args.claude, args.codex
        self.fake = FakeAnthropic()
        self.subjects: dict[str, set] = {}
        manifest = json.loads((ROOT / "services/clients/plugins/devagotchi/.claude-plugin/plugin.json").read_text(encoding="utf-8"))
        self.version = manifest["mcpServers"]["devagotchi"]["headers"]["X-Devagotchi-Plugin"]
        # Codex's header is the line the connect skill gives it, the same version.
        skill = (ROOT / "services/clients/plugins/devagotchi/skills/connect/SKILL.md").read_text(encoding="utf-8")
        found = re.search(r'http_headers = \{ "X-Devagotchi-Plugin" = "([^"]+)" \}', skill)
        self.codex_header = found.group(0) if found else ""
        if not found or found.group(1) != self.version:
            raise SystemExit("the connect skill's Codex header must name the plugin's version " + self.version)
        self.proxy = 0


def versions(ctx) -> dict:
    found = {"python": platform.python_version(), "platform": f"{platform.system()} {platform.machine()}"}
    for name, binary in (("claude", ctx.claude), ("codex", ctx.codex)):
        if binary:
            found[name] = subprocess.run([binary, "--version"], capture_output=True, text=True,
                                         timeout=60).stdout.strip()
    return found


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--devagotchi", required=True, type=Path, help="the built binary")
    parser.add_argument("--claude", default=shutil.which("claude"), help="Claude Code (default: on PATH)")
    parser.add_argument("--codex", default=shutil.which("codex"), help="Codex CLI (default: on PATH)")
    parser.add_argument("--only", choices=("claude", "codex"), help="run one client")
    parser.add_argument("--forms", default="site,app,mcp,ip,self", help="the address forms to run")
    parser.add_argument("--receipt", help="write the run's receipt (JSON) here")
    parser.add_argument("--keep", action="store_true", help="keep the work directory")
    parser.add_argument("--work-root", type=Path, help="where the throwaway homes go (default: the system's temp)")
    args = parser.parse_args()
    binary = args.devagotchi.resolve()
    cloud_db = os.environ.get("DEVAGOTCHI_HUB_STORAGE_URL", "")
    self_db = os.environ.get("DEVAGOTCHI_HUB_SELF_STORAGE_URL", "")
    if not (cloud_db.startswith(("postgres://", "postgresql://")) and self_db.startswith(("postgres://", "postgresql://"))):
        sys.exit("set DEVAGOTCHI_HUB_STORAGE_URL and DEVAGOTCHI_HUB_SELF_STORAGE_URL to two empty Postgres databases")
    if args.only == "claude":
        args.codex = None
    if args.only == "codex":
        args.claude = None
    clients = [name for name, binary in (("claude", args.claude), ("codex", args.codex)) if binary]
    if not clients:
        sys.exit("neither claude nor codex was found: install one, or name it with --claude/--codex")
    for name in ("claude", "codex"):
        if name not in clients and args.only is None:
            print(f"NOT RUN {name}: not found on PATH (name it with --{name})", flush=True)
    work = Path(tempfile.mkdtemp(prefix="plugins-connect-", dir=args.work_root)).resolve()
    ctx = Context(args, work)
    started, ok, hubs, runs = time.time(), False, [], []
    try:
        cloud = Hub("commercial", binary, work / "cloud", cloud_db, {
            "tenancy": {"mode": "multi"},
            "hosts": {"site": DOMAIN, "auth": f"auth.{DOMAIN}", "mcp": f"mcp.{DOMAIN}", "api": f"api.{DOMAIN}"},
        }, f"http://app.{DOMAIN}:{{front}}")
        hubs.append(cloud)
        own = Hub("self-hosted", binary, work / "self", self_db, {"tenancy": {"mode": "single"}}, None)
        hubs.append(own)
        ctx.proxy = cloud.front.port
        port = cloud.front.port
        forms = {"site": (cloud, f"http://{DOMAIN}:{port}"), "app": (cloud, f"http://app.{DOMAIN}:{port}"),
                 "mcp": (cloud, f"http://mcp.{DOMAIN}:{port}"), "ip": (cloud, f"http://127.0.0.1:{port}"),
                 "self": (own, own.url)}
        skill = (ROOT / "services/clients/plugins/devagotchi/skills/connect/SKILL.md").read_text(encoding="utf-8")
        check(all(words in skill.replace("\n    ", " ") for words in EDITION_WORDS.values()),
              "the connect skill tells the person each edition in the words printed below", EDITION_WORDS)
        cloud_person = Person("plugins@example.test", new=True)
        owner = Person("owner@example.test", new=True)
        claim(own, owner)
        card = discover(forms["site"][1], ctx.proxy)
        check(card["edition"] == "cloud" and card.get("sign_up") == "open",
              "the commercial hub is the cloud edition and takes sign-ups", card)
        for client in clients:
            for form in [f.strip() for f in args.forms.split(",") if f.strip()]:
                hub, given = forms[form]
                print(f"== {client}, given {given} ({form})", flush=True)
                one = Run(ctx, client, form, hub, given, cloud_person if hub is cloud else owner)
                runs.append(one.result)
                getattr(one, client)()
                check(one.result["edition"] == ("cloud" if hub is cloud else "self-hosted"),
                      f"{client} ({form}): the edition reached is the {one.result['edition']} one", one.result)
                found = one.result["direct"]
                if found.get("answers_here") and one.result["mcp"].removesuffix("/mcp") != given.rstrip("/"):
                    note(f"{given}/mcp answers on that name and names it: Claude Code connects to it as given too")
                    if client == "claude":
                        print(f"== claude, kept at {given} itself ({form}, no discovery)", flush=True)
                        again = Run(ctx, client, form + "-as-given", hub, given, one.person, as_given=True)
                        runs.append(again.result)
                        again.claude()
                elif found.get("answers_here"):
                    note(f"{given}/mcp answers on that name and names it: the address given is the one the hub states")
                elif one.result["mcp"].removesuffix("/mcp") != given.rstrip("/"):
                    note(f"{given}/mcp does not answer for that name ({found.get('status')}"
                         f"{', sent to ' + found['sent_to'] if found.get('sent_to') else ''}"
                         f"{', resource ' + found['resource'] if found.get('resource') else ''}): "
                         f"the plugin connects to {one.result['mcp']}, the address the hub states")
        for hub_name, subjects in ctx.subjects.items():
            check(len(subjects) == 1, f"every client and every address on the {hub_name} hub is one account", subjects)
        for hub in [hub for hub in hubs if hub.name in ctx.subjects]:
            status, _, body = signed_in_apps(hub, cloud_person if hub is cloud else owner, ctx.proxy)
            names = sorted({app["name"] for app in json.loads(body).get("apps", [])}) if status == 200 else []
            for client in clients:
                check(any(client in name.lower() for name in names),
                      f"the {hub.name} hub lists the {client} connection under its registered name", names or body[:600])
        ok = True
    except Failed as failure:
        print(f"FAIL {redact(str(failure))}", flush=True)
    except Exception:
        print(f"FAIL {redact(traceback.format_exc())}", flush=True)
    finally:
        ctx.fake.close()
        for hub in hubs:
            hub.stop()
            if not ok:
                print(f"--- {hub.name} hub log (tail)", redact(hub.log.read_text(errors="replace")[-3000:]), sep="\n")
        seconds = round(time.time() - started, 1)
        if args.receipt:
            commit = subprocess.run(["git", "rev-parse", "HEAD"], capture_output=True, text=True, cwd=ROOT).stdout.strip()
            Path(args.receipt).write_text(json.dumps({
                "status": "passed" if ok else "failed", "what": "tests/plugins_connect.py",
                "recorded_at": datetime.now(timezone.utc).isoformat(timespec="seconds"), "seconds": seconds,
                "source_commit": commit, "versions": versions(ctx), "runs": runs, "steps": STEPS,
                "requests": [e for hub in hubs for e in hub.front.entries if e["client"] != "browser"],
                "redaction": "codes, state, challenges and tokens are never kept",
            }, indent=2, default=sorted) + "\n")
        if args.keep:
            print(f"kept {work}")
        else:
            shutil.rmtree(work, ignore_errors=True)
    print(("PLUGINS CONNECT PASSED" if ok else "PLUGINS CONNECT FAILED") + f" in {seconds} s", flush=True)
    return 0 if ok else 1


def signed_in_apps(hub: Hub, person: Person, proxy: int):
    """The connected apps as the person's own account page lists them, signed in afresh on the
    app's own name: a session is that name's alone (ADR 0011, 6), so the sign-in is where the
    page is read."""
    browser = Browser(proxy)
    status, headers, page = browser.go(hub.url + "/auth/password", {"email": person.email,
                                                                    "password": person.password,
                                                                    "return_to": "/account"})
    check(status == 303, f"the person signs in on the {hub.name} hub's own page", page[:600])
    return browser.go(hub.url + "/api/v1/identity/apps")


if __name__ == "__main__":
    sys.exit(main())
