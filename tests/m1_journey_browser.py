#!/usr/bin/env python3
"""Milestone 1, the whole journey on one hub as one system (ADR 0020; the operator, 2026-12-22: "a
true foundation to extend and test myself as a customer and the official mcp, auth, identity
manager, creating myself as a customer, the automatic URL we established").

A fresh hosted hub, as a commercial install starts (sign-ups closed, the spaces' suffix set), with
the UI build it serves:

1. The claim: `devagotchi hub claim-link` hands out the link; the person sets the built-in
   account's password, then makes their own sign-in (no age, no customer field), and lands in
   Cloud Admin's setup guide signed in.
2. The operator opens the hub's own space in the app (Home), the hub's home tenant: staff, not a
   customer (ADR 0020, amended 2026-12-25); a space of theirs as a customer comes by invite.
3. Their AI connects through the hub's own OAuth: dynamic client registration and PKCE, the
   consent approved in the browser, the code exchanged for tokens; MCP `whoami` answers as the
   operator, in their own space.
3b. The hub's own space's automatic address: the address page lists its random name alone (the
   operator, staff, is given no username address), and an AI client given only that address's
   `/mcp` finds that address's
   protected-resource metadata, registers with the hub's own authorization server, has the person
   sign in and consent in the browser, and `whoami` there answers with the operator's own space.
4. Cloud Admin › Sign-ups › Invites: an invite made; its link shown once.
5. A second person, in another browser, signs up with it while sign-ups are closed, and gets a
   space of their own; their AI connects the same way and `whoami` names their space, not the
   operator's; neither sees the other's machines or apps.
5b. The second person's space answers at its own random address the same way, and a token minted
   for one person's address is refused at the other's (ADR 0011: tokens are per name), as is the
   operator's token for the hub's own address.
2b. The app's pages under the hub's own security policy (POA&M 195), at 1280 by 900: every font
   face their stylesheets declare loads and nothing is refused (`served_pages.py`), on Home, the
   address page, Cloud Admin's Sign-ups and the pages before sign-in; Home offers the passkey with
   the shared button; both side menus run to the window's foot; the address page is in the app's
   shell.
6. Who may sign up, read once and said the same everywhere: while sign-ups are closed a stranger
   sees "Have an invite?" (on the sign-in page and the landing), which opens the sign-up page's
   code field; the operator opens a waiting list, then opens sign-ups, then lets nobody in, and
   the tab, the landing's button and its words say each one: by invite, the waiting list, sign up
   with the email this hub takes, no sign-up at all (POA&M 65). (A hub that takes no strangers
   offers no sign-up at all: that edition is the Rust test
   `identity::onboarding::tests::admission`'s.)
7. On a bare hub, its log has a line for each act (POA&M 194): the claim, the master account, the
   invite made and used, the second person's account, the sign-ins and the rule's changes, each
   with its request id and no email address.

Two ways to run it, one flag apart:

- A bare hub (the default): this binary serves a hosted hub on `http://localhost:<port>`, its
  spaces under `hub.localhost` (every `*.localhost` name is this machine; the AI client here
  resolves them to loopback, as browsers do). Needs a Postgres (`DEVAGOTCHI_HUB_STORAGE_URL`, an
  empty database):

      DEVAGOTCHI_HUB_STORAGE_URL=postgres://… DEVAGOTCHI_HUB_UI="$PWD/apps/web/build" \\
          python tests/m1_journey_browser.py --channel chrome --devagotchi "$PWD/target/debug/devagotchi"

- A compose stack with its own Caddy (`--stack DIR`, the folder of a fresh, unclaimed stack's
  `.env`, installed as a hosted hub: `--tenancy multi`, sign-ups closed, its suffix in
  `DEVAGOTCHI_HUB_TENANCY_DOMAINS`): everything goes over HTTPS through Caddy, each space's
  address getting its certificate on demand behind `/tls/ask`. On a stack whose names are under
  `localhost` Caddy's own CA signs them; its root is read from the stack and trusted here (and the
  browser is told to accept it), so the AI client still checks every certificate:

      python tests/m1_journey_browser.py --channel chrome --stack deploy/compose
"""

import argparse
import base64
import hashlib
import json
import os
import re
import secrets
import socket
import ssl
import subprocess
import sys
import tempfile
import urllib.parse
import urllib.request
from pathlib import Path

import operator_browser
from claim_browser import claim_in_browser, fill_person, free_port, serve, stop, until, wait_ready
from clients_oauth import Callback
from mcp_payload import payload
from operator_browser import NoRedirect, Person, call
from hub_log import acts_logged
from served_pages import offered, set_rule, the_app_pages
from workflow_browser import Connector

OPERATOR = {
    "first": "Ada", "last": "Lovelace", "username": "ada", "email": "ada@example.com",
    "password": "a quiet lantern by the orchard",
}
CUSTOMER = {
    "first": "Grace", "last": "Hopper", "username": "grace", "email": "grace@example.com",
    "password": "the harbour lights at dawn",
}
# The bare hub's spaces' suffix: every name under `localhost` is this machine.
BARE_SUFFIX = "hub.localhost"
# Whether the browser accepts the stack's own CA (`--stack` on a `localhost` stack).
ACCEPT_STACK_CA = False


def loopback_for_localhost_names() -> None:
    """Every `*.localhost` name is this machine (RFC 6761 §6.3), as browsers already treat it: the
    AI client here resolves them to loopback too, so a space's address is reached by its own name
    (its `Host`, its TLS server name) without any DNS."""
    real = socket.getaddrinfo

    def getaddrinfo(host, *args, **kwargs):
        if isinstance(host, str) and host.lower().rstrip(".").endswith(".localhost"):
            host = "127.0.0.1"
        return real(host, *args, **kwargs)

    socket.getaddrinfo = getaddrinfo


def trust(ca: Path | None) -> None:
    """The AI client's HTTPS checks every certificate against the system's roots and, for a local
    stack, the stack's own CA root."""
    context = ssl.create_default_context()
    if ca is not None:
        context.load_verify_locations(cafile=str(ca))
    operator_browser.OPENER = urllib.request.build_opener(
        NoRedirect, urllib.request.HTTPSHandler(context=context))


def new_page(browser):
    return browser.new_context(ignore_https_errors=ACCEPT_STACK_CA).new_page()


def session_of(page) -> dict:
    return page.evaluate("fetch('/api/v1/identity/session').then(r => r.json())")


def addresses_of(page) -> list:
    """The space's addresses, as its address page reads them: each host, its kind and its MCP
    address."""
    answer = page.evaluate("fetch('/api/v1/tenancy/address').then(r => r.json())")
    assert "addresses" in answer, answer
    return answer["addresses"]


def connect_ai(page, url: str, name: str) -> tuple:
    """An AI client connects as the person signed in on `page`: DCR, PKCE, the consent approved
    in the browser, the code for tokens. The client and its `whoami`."""
    ai = Connector(url, name)
    page.goto(ai.authorize_url)
    page.wait_for_selector("button[value=approve]", timeout=15_000)
    page.click("button[value=approve]")
    page.wait_for_url(re.compile(re.escape(ai.redirect) + r"\?.*code="), timeout=15_000)
    ai.finish()
    answer = ai.tool("whoami")
    assert not answer.get("isError"), answer
    return ai, payload(answer)


class AtAddress:
    """An AI client given nothing but an MCP address, as Claude Code and Codex are (MCP's
    authorization spec): its first call is refused with where the address's protected-resource
    metadata is (RFC 9728); that metadata names exactly this address and the authorization server;
    the server's own metadata (RFC 8414) gives where to register (RFC 7591), authorize and get
    tokens; the token is asked for this address (RFC 8707) and every call goes to this address."""

    INITIALIZE = json.dumps({"jsonrpc": "2.0", "id": 0, "method": "initialize", "params": {
        "protocolVersion": "2025-06-18", "capabilities": {},
        "clientInfo": {"name": "m1_journey", "version": "1"}}}).encode()

    def __init__(self, mcp: str, name: str):
        assert mcp.endswith("/mcp"), mcp
        self.mcp, self.hub = mcp, mcp[: -len("/mcp")]
        status, headers, body = call(mcp, self.INITIALIZE, {
            "Accept": "application/json, text/event-stream", "Content-Type": "application/json"})
        assert status == 401, (status, body[:300])
        challenge = headers.get("WWW-Authenticate", "")
        found = re.search(r'resource_metadata="([^"]+)"', challenge)
        assert found, challenge
        self.metadata_url = found.group(1)
        assert self.metadata_url == f"{self.hub}/.well-known/oauth-protected-resource/mcp", self.metadata_url
        status, _, body = call(self.metadata_url)
        assert status == 200, body
        self.metadata = json.loads(body)
        assert self.metadata["resource"] == mcp, self.metadata
        self.issuer = self.metadata["authorization_servers"][0]
        status, _, body = call(f"{self.issuer}/.well-known/oauth-authorization-server")
        assert status == 200, body
        server = json.loads(body)
        assert server["issuer"] == self.issuer, server
        self.token_endpoint = server["token_endpoint"]
        self.callback = Callback()
        self.redirect = self.callback.uri
        status, _, body = call(server["registration_endpoint"], json.dumps(
            {"client_name": name, "redirect_uris": [self.redirect]}).encode(),
            {"Content-Type": "application/json"})
        assert status in (200, 201), body
        self.client = json.loads(body)["client_id"]
        self.verifier = secrets.token_urlsafe(48)
        challenge = base64.urlsafe_b64encode(
            hashlib.sha256(self.verifier.encode()).digest()).rstrip(b"=").decode()
        self.authorize_url = server["authorization_endpoint"] + "?" + urllib.parse.urlencode({
            "response_type": "code", "client_id": self.client, "redirect_uri": self.redirect,
            "code_challenge": challenge, "code_challenge_method": "S256", "state": "s9",
            "resource": mcp, "scope": "mcp offline_access",
        })
        self.token = None
        self.session = None

    def finish(self) -> None:
        code = self.callback.wait()["code"]
        status, _, body = call(self.token_endpoint, urllib.parse.urlencode({
            "grant_type": "authorization_code", "code": code, "redirect_uri": self.redirect,
            "client_id": self.client, "code_verifier": self.verifier, "resource": self.mcp,
        }).encode(), {"Content-Type": "application/x-www-form-urlencoded"})
        assert status == 200, body
        self.token = json.loads(body)["access_token"]

    def tool(self, name: str, arguments: dict = None) -> dict:
        return Person.mcp(self, "tools/call", {"name": name, "arguments": arguments or {}})


def connect_at(page, mcp: str, name: str) -> tuple:
    """An AI client given only the space's MCP address connects through the hub's own sign-in and
    consent in the person's browser: the client and its `whoami` there."""
    ai = AtAddress(mcp, name)
    page.goto(ai.authorize_url)
    page.wait_for_selector("button[value=approve]", timeout=15_000)
    page.click("button[value=approve]")
    page.wait_for_url(re.compile(re.escape(ai.redirect) + r"\?.*code="), timeout=15_000)
    ai.finish()
    answer = ai.tool("whoami")
    assert not answer.get("isError"), answer
    return ai, payload(answer)


def refused_at(mcp: str, token: str) -> int:
    """A call at `mcp` with `token`: its status (401 when the token is not for that address)."""
    status, _, _ = call(mcp, AtAddress.INITIALIZE, {
        "Authorization": f"Bearer {token}", "Accept": "application/json, text/event-stream",
        "Content-Type": "application/json"})
    return status


def read_env(directory: Path) -> dict:
    values = {}
    for line in (directory / ".env").read_text().splitlines():
        if "=" in line and not line.lstrip().startswith("#"):
            key, value = line.split("=", 1)
            values[key.strip()] = value.strip().strip("'\"")
    return values


def compose(directory: Path, *words: str, timeout: int = 60) -> subprocess.CompletedProcess:
    return subprocess.run(["docker", "compose", *words], cwd=directory, capture_output=True,
                          text=True, timeout=timeout)


class Bare:
    """A hosted hub this binary serves on loopback, its spaces under `hub.localhost`."""

    def __init__(self, devagotchi: str):
        if not os.environ.get("DEVAGOTCHI_HUB_STORAGE_URL"):
            raise SystemExit("set DEVAGOTCHI_HUB_STORAGE_URL to an empty Postgres database")
        self.devagotchi = devagotchi
        self.work = Path(tempfile.mkdtemp(prefix="m1-journey-"))
        self.state, self.config = self.work / "state", self.work / "hub.json"
        port = free_port()
        self.url = f"http://localhost:{port}"
        self.suffix = BARE_SUFFIX
        self.config.write_text(json.dumps({
            "listen": f"127.0.0.1:{port}",
            "public_url": self.url,
            "auth": {"mode": "hub"},
            "tenancy": {"mode": "multi", "domains": [BARE_SUFFIX]},
            "brokers": [],
            "grants": [],
        }))
        self.env = {**os.environ, "DEVAGOTCHI_HUB_SIGN_UP_START": "invite_only",
                    "DEVAGOTCHI_HUB_TENANCY": "", "DEVAGOTCHI_HUB_OPERATORS": "",
                    "DEVAGOTCHI_HUB_TENANCY_DOMAINS": ""}
        self.hub = serve(devagotchi, self.state, self.config, self.work / "hub.log", self.env)

    def ready(self) -> None:
        wait_ready(self.url, self.hub, self.work / "hub.log")

    def claim_link(self) -> tuple:
        printed = subprocess.run(
            [self.devagotchi, "hub", "claim-link", "--state-dir", str(self.state), "--config", str(self.config)],
            capture_output=True, text=True, env=self.env, timeout=60,
        )
        return printed.returncode, printed.stdout.strip(), printed.stderr

    def close(self) -> None:
        stop(self.hub)


class Stack:
    """A compose stack, reached through its own Caddy over HTTPS."""

    def __init__(self, directory: str, ca: str | None):
        global ACCEPT_STACK_CA
        self.dir = Path(directory).resolve()
        env = read_env(self.dir)
        self.url = env.get("DEVAGOTCHI_PUBLIC_URL") or f"https://{env['DEVAGOTCHI_DOMAIN']}"
        self.url = self.url.rstrip("/")
        suffixes = [one for one in env.get("DEVAGOTCHI_HUB_TENANCY_DOMAINS", "").split(",") if one]
        assert suffixes, "the stack's .env names no DEVAGOTCHI_HUB_TENANCY_DOMAINS: install it as a hosted hub"
        self.suffix = suffixes[0]
        host = urllib.parse.urlsplit(self.url).hostname or ""
        local = host == "localhost" or host.endswith(".localhost")
        if ca:
            self.ca = Path(ca)
        elif local:
            # Caddy's own CA signs a local stack's names: its root, read from the stack.
            root = compose(self.dir, "exec", "-T", "caddy", "cat", "/data/caddy/pki/authorities/local/root.crt")
            assert root.returncode == 0 and "BEGIN CERTIFICATE" in root.stdout, root.stderr
            self.ca = Path(tempfile.mkdtemp(prefix="m1-stack-")) / "caddy-root.crt"
            self.ca.write_text(root.stdout)
        else:
            self.ca = None
        ACCEPT_STACK_CA = self.ca is not None
        trust(self.ca)

    def ready(self) -> None:
        def answers() -> bool:
            try:
                status, _, _ = call(f"{self.url}/healthz", timeout=10)
                return status == 200
            except OSError:
                return False
        until(answers, f"the stack answers {self.url}/healthz through Caddy", timeout=180)

    def claim_link(self) -> tuple:
        printed = compose(self.dir, "exec", "-T", "hub", "devagotchi", "hub", "claim-link",
                          "--state-dir", "/var/lib/devagotchi", "--config", "/etc/devagotchi/hub.json")
        return printed.returncode, printed.stdout.strip(), printed.stderr

    def close(self) -> None:
        pass


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--devagotchi", help="absolute path of the binary (a bare hub; not with --stack)")
    parser.add_argument("--stack", help="the folder of a fresh compose stack's .env, reached through its Caddy")
    parser.add_argument("--ca", help="with --stack: a CA root to trust beside the system's (default: the stack Caddy's own, for a localhost stack)")
    parser.add_argument("--allow-skip", action="store_true",
                        help="exit 0 when Playwright is missing instead of failing")
    parser.add_argument("--channel", default=None,
                        help="a browser already installed (e.g. chrome) instead of Playwright's")
    args = parser.parse_args()
    if bool(args.stack) == bool(args.devagotchi):
        parser.error("give --devagotchi (a bare hub) or --stack (a compose stack), one of them")
    try:
        from playwright.sync_api import sync_playwright
    except ImportError:
        print("NOT RUN: Python Playwright is not installed")
        return 0 if args.allow_skip else 2

    loopback_for_localhost_names()
    hub = Stack(args.stack, args.ca) if args.stack else Bare(args.devagotchi)
    url, suffix = hub.url, hub.suffix
    try:
        hub.ready()
        code, link, said = hub.claim_link()
        assert code == 0, said
        assert link, "the hub is claimed already: the journey needs a fresh one"
        assert "paste this link to the person" in said, said

        with sync_playwright() as p:
            browser = p.chromium.launch(channel=args.channel)
            operator = new_page(browser)

            # 1. The claim, as the person does it from the link.
            claim_in_browser(operator, link, url, OPERATOR)
            me = session_of(operator)
            assert me["signed_in"] and me["staff"] and not me["builtin"] and not me["needs_profile"], me
            print("PASS 1 the claim: the built-in password, then the master account, signed in")

            # 2. As a customer: their own space, the app's Home.
            operator.goto(url + "/home")
            until(lambda: "Welcome back, Ada Lovelace" in operator.inner_text("main"), "the operator's Home")
            print("PASS 2 the operator opens the hub's own space in the app")

            # 2b. The app's pages under the hub's own policy, as the person has them on a computer.
            the_app_pages(operator, browser, url, until, ACCEPT_STACK_CA)
            print("PASS 2b the app's pages load every font face under the hub's policy, nothing refused; the passkey "
                  "offer is the shared button; both side menus reach the window's foot; the address page has the shell")

            # 3. Their AI, through the hub's own OAuth.
            at_hub, mine = connect_ai(operator, url, "Claude")
            assert mine.get("owner") is True and mine.get("via") == "hub", mine
            operator_space = mine.get("tenant")
            assert operator_space and mine.get("access") == "admitted", mine
            print(f"PASS 3 an AI connected through DCR, PKCE and consent; whoami: the operator, space {operator_space}")

            # 3b. The hub's own space's automatic address: its random name alone; the operator is
            # staff and is given no username address (ADR 0020, amended 2026-12-25).
            operator.goto(url + "/home")
            rows = {row["kind"]: row for row in addresses_of(operator)}
            assert set(rows) == {"random"}, rows
            assert rows["random"]["host"].endswith(f".{suffix}"), rows
            operator_mcp = rows["random"]["mcp"]
            at_mine, there = connect_at(operator, operator_mcp, "Claude at my address")
            assert there.get("tenant") == operator_space and there.get("owner") is True, there
            assert there.get("subject") == mine.get("subject"), (mine, there)
            print(f"PASS 3b the hub's own space answers at its random address {operator_mcp} and at no username "
                  f"address: discovery names it, the hub's sign-in and consent, whoami there is space {operator_space}")

            # 4. An invite from Cloud Admin.
            operator.goto(url + "/cloud/signups/invites")
            operator.get_by_label("Who it is for").fill("For Grace")
            operator.get_by_role("button", name="Make the invite").click()
            invite = until(
                lambda: re.search(rf"{re.escape(url)}/signup#invite=[0-9A-Z-]{{19}}", operator.inner_text("main")),
                "the invite's link").group(0)
            print("PASS 4 an invite made in Cloud Admin, while sign-ups are closed")

            # 5. A second person signs up with it and gets a space of their own.
            customer = new_page(browser)
            customer.goto(invite)
            until(lambda: "This invite works." in customer.inner_text("main"), "the invite checked")
            fill_person(customer, CUSTOMER, "I am 18 or older")
            customer.get_by_role("button", name="Make my account").click()
            customer.wait_for_url(lambda now: "/signup" not in now, timeout=20_000)
            them = session_of(customer)
            assert them["signed_in"] and not them["staff"] and not them["needs_profile"], them
            _, theirs = connect_ai(customer, url, "Codex")
            assert theirs.get("owner") is False, theirs
            their_space = theirs.get("tenant")
            assert their_space and their_space != operator_space, (operator_space, theirs)
            assert theirs.get("access") == "admitted", theirs
            assert theirs.get("subject") != mine.get("subject"), (mine, theirs)
            for page, other in ((customer, "Claude"), (operator, "Codex")):
                # Back on the hub: each page ended on its AI app's redirect address.
                page.goto(url + "/home")
                apps = page.evaluate("fetch('/api/v1/identity/apps').then(r => r.json())")
                names = [app["name"] for app in apps.get("apps", [])]
                assert other not in names, f"a space shows another's AI app: {names}"
            print(f"PASS 5 the second person signed up with the invite; their space {their_space} is their own")

            # 5b. Their space at its own random address; one person's token is refused at the other's.
            customer.goto(url + "/home")
            their_rows = addresses_of(customer)
            assert [row["kind"] for row in their_rows] == ["random"], their_rows
            assert their_rows[0]["host"].endswith(f".{suffix}"), their_rows
            customer_mcp = their_rows[0]["mcp"]
            at_theirs, over_there = connect_at(customer, customer_mcp, "Codex at my address")
            assert over_there.get("tenant") == their_space and over_there.get("owner") is False, over_there
            assert refused_at(customer_mcp, at_mine.token) == 401, "the operator's token at the customer's address"
            assert refused_at(operator_mcp, at_theirs.token) == 401, "the customer's token at the operator's address"
            assert refused_at(customer_mcp, at_hub.token) == 401, "a token for the hub's own address at a space's"
            assert refused_at(operator_mcp, at_mine.token) == 200, "the operator's token at their own address"
            print(f"PASS 5b the second person's space answers at {customer_mcp}, whoami their own space; "
                  "each address refuses a token minted for the other's, and one for the hub's own address")

            # 6. Who may sign up, the same on every page: invite only, a waiting list, open, nobody.
            promise = "made the moment it connects"
            tabs, button, lead = offered(browser, url, ACCEPT_STACK_CA)
            assert tabs == ["Sign in", "Have an invite?"] and button == "Have an invite?", (tabs, button)
            assert "Sign-up is by invite for now" in lead and promise not in lead, lead
            stranger = new_page(browser)
            stranger.goto(url + "/auth/login")
            # The page's own link opens the sign-up page; the site's bar above it says the same words
            # and goes to the sign-in page's sign-up tab (POA&M 317), so the page's link is the one
            # that leads to /signup.
            stranger.locator('a[href*="/signup"]', has_text="Have an invite?").click()
            stranger.wait_for_url(f"{url}/signup", timeout=15_000)
            code_field = stranger.get_by_label("Invite code")
            until(lambda: code_field.is_visible(), "the sign-up page's code field")
            assert code_field.get_attribute("required") is not None
            stranger.context.close()
            set_rule(operator, "early_access")
            tabs, button, lead = offered(browser, url, ACCEPT_STACK_CA)
            assert tabs == ["Sign in", "Sign up"] and button == "Join the waiting list", (tabs, button)
            assert "Join the waiting list with your email" in lead, lead
            set_rule(operator, "open")
            tabs, button, lead = offered(browser, url, ACCEPT_STACK_CA)
            assert tabs == ["Sign in", "Sign up"] and button == "Start for free", (tabs, button)
            # This hub has no sign-in provider and makes no account on connect: it says neither.
            assert "Sign up for free with your email," in lead and "Google" not in lead, lead
            set_rule(operator, "none")
            tabs, button, lead = offered(browser, url, ACCEPT_STACK_CA)
            assert tabs in ([], ["Sign in"]) and button is None, (tabs, button)
            assert "It takes no new sign-ups for now" in lead, lead
            set_rule(operator, "closed")
            print("PASS 6 who may sign up, said the same on the sign-in page, the landing and the sign-up page: "
                  "invite only (Have an invite?, the code field), a waiting list, open, nobody; the landing's "
                  "words name only the ways in this hub has")
            browser.close()

        # 7. The log, on a bare hub (a stack's is the container's): a line for each act.
        if not args.stack:
            kinds = acts_logged(hub.state, until)
            print(f"PASS 7 the log has a line for each act, with its request id: {kinds}")
    finally:
        hub.close()
    print(f"M1 JOURNEY PASSED ({'the stack through its Caddy, ' + url if args.stack else 'a bare hub, ' + url})")
    return 0


if __name__ == "__main__":
    sys.exit(main())
