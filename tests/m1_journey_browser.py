#!/usr/bin/env python3
"""Milestone 1, the whole journey on one hub as one system (ADR 0020; the operator, 2026-12-22: "a
true foundation to extend and test myself as a customer and the official mcp, auth, identity
manager").

A fresh hosted hub, as a commercial install starts (sign-ups closed), with the UI build it serves:

1. The claim: `devagotchi hub claim-link` hands out the link; the person sets the built-in
   account's password, then makes their own master account, and lands in the hub signed in.
2. As a customer: the operator opens their own space in the app (Home), which is the hub's home
   tenant, theirs (one account with roles: the owner is a customer too).
3. Their AI connects through the hub's own OAuth: dynamic client registration and PKCE, the
   consent approved in the browser, the code exchanged for tokens; MCP `whoami` answers as the
   operator, in their own space.
4. Cloud Admin › Sign-ups › Invites: an invite made; its link shown once.
5. A second person, in another browser, signs up with it while sign-ups are closed, and gets a
   space of their own; their AI connects the same way and `whoami` names their space, not the
   operator's; neither sees the other's machines or apps.
6. Who may sign up, read once and said the same everywhere: while sign-ups are closed a stranger
   sees "Have an invite?" (on the sign-in page and the landing), which opens the sign-up page's
   code field; the operator opens a waiting list, then opens sign-ups, and the tab and the
   landing's button say each one. (A hub that takes no strangers offers no sign-up at all: that
   edition is the Rust test `identity::onboarding::tests::admission`'s.)

Needs Python Playwright and a Postgres for the hub (`DEVAGOTCHI_HUB_STORAGE_URL`, an empty
database). Locally:

    DEVAGOTCHI_HUB_STORAGE_URL=postgres://… DEVAGOTCHI_HUB_UI="$PWD/ui/build" \\
        python tests/m1_journey_browser.py --channel chrome --devagotchi "$PWD/target/debug/devagotchi"
"""

import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

from claim_browser import claim_in_browser, fill_person, free_port, serve, stop, until, wait_ready
from mcp_payload import payload
from workflow_browser import Connector

OPERATOR = {
    "first": "Ada", "last": "Lovelace", "username": "ada", "email": "ada@example.com",
    "password": "a quiet lantern by the orchard",
}
CUSTOMER = {
    "first": "Grace", "last": "Hopper", "username": "grace", "email": "grace@example.com",
    "password": "the harbour lights at dawn",
}


def session_of(page) -> dict:
    return page.evaluate("fetch('/api/v1/identity/session').then(r => r.json())")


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


def offered(browser, url: str) -> tuple:
    """What a stranger is offered: the sign-in page's tabs and the landing's sign-up button."""
    page = browser.new_context().new_page()
    page.goto(url + "/auth/login")
    tabs = page.locator("p.tabs a").all_inner_texts()
    page.goto(url + "/")
    button = page.locator("a.button.primary[href='/auth/login?tab=up']").first.inner_text()
    page.context.close()
    return tabs, button


def set_rule(page, mode: str) -> None:
    """The operator chooses who may sign up, as Cloud Admin › Sign-ups does."""
    status = page.evaluate(
        """mode => fetch('/api/v1/tenancy/sign-up', {method: 'POST',
             headers: {'content-type': 'application/json'}, body: JSON.stringify({mode})})
           .then(r => r.status)""",
        mode,
    )
    assert status == 200, (mode, status)


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--devagotchi", required=True, help="absolute path of the binary")
    parser.add_argument("--allow-skip", action="store_true",
                        help="exit 0 when Playwright is missing instead of failing")
    parser.add_argument("--channel", default=None,
                        help="a browser already installed (e.g. chrome) instead of Playwright's")
    args = parser.parse_args()
    try:
        from playwright.sync_api import sync_playwright
    except ImportError:
        print("NOT RUN: Python Playwright is not installed")
        return 0 if args.allow_skip else 2
    if not os.environ.get("DEVAGOTCHI_HUB_STORAGE_URL"):
        raise SystemExit("set DEVAGOTCHI_HUB_STORAGE_URL to an empty Postgres database")

    work = Path(tempfile.mkdtemp(prefix="m1-journey-"))
    state, config = work / "state", work / "hub.json"
    port = free_port()
    url = f"http://localhost:{port}"
    config.write_text(json.dumps({
        "listen": f"127.0.0.1:{port}",
        "public_url": url,
        "auth": {"mode": "hub"},
        "tenancy": {"mode": "multi"},
        "brokers": [],
        "grants": [],
    }))
    env = {**os.environ, "DEVAGOTCHI_HUB_SIGN_UP_START": "closed",
           "DEVAGOTCHI_HUB_TENANCY": "", "DEVAGOTCHI_HUB_OPERATORS": ""}
    hub = serve(args.devagotchi, state, config, work / "hub.log", env)
    try:
        wait_ready(url, hub, work / "hub.log")
        printed = subprocess.run(
            [args.devagotchi, "hub", "claim-link", "--state-dir", str(state), "--config", str(config)],
            capture_output=True, text=True, env=env, timeout=60,
        )
        assert printed.returncode == 0, printed.stderr
        link = printed.stdout.strip()
        assert "paste this link to the person" in printed.stderr, printed.stderr

        with sync_playwright() as p:
            browser = p.chromium.launch(channel=args.channel)
            operator = browser.new_context().new_page()

            # 1. The claim, as the person does it from the link.
            claim_in_browser(operator, link, url, OPERATOR)
            me = session_of(operator)
            assert me["signed_in"] and me["staff"] and not me["builtin"] and not me["needs_profile"], me
            print("PASS 1 the claim: the built-in password, then the master account, signed in")

            # 2. As a customer: their own space, the app's Home.
            operator.goto(url + "/home")
            until(lambda: "Welcome back, Ada Lovelace" in operator.inner_text("main"), "the operator's Home")
            print("PASS 2 the operator opens their own space in the app as a customer")

            # 3. Their AI, through the hub's own OAuth.
            _, mine = connect_ai(operator, url, "Claude")
            assert mine.get("owner") is True and mine.get("via") == "hub", mine
            operator_space = mine.get("tenant")
            assert operator_space and mine.get("access") == "admitted", mine
            print(f"PASS 3 an AI connected through DCR, PKCE and consent; whoami: the operator, space {operator_space}")

            # 4. An invite from Cloud Admin.
            operator.goto(url + "/cloud/signups/invites")
            operator.get_by_label("Who it is for").fill("For Grace")
            operator.get_by_role("button", name="Make the invite").click()
            invite = until(
                lambda: re.search(rf"{re.escape(url)}/signup#invite=[0-9A-Z-]{{19}}", operator.inner_text("main")),
                "the invite's link").group(0)
            print("PASS 4 an invite made in Cloud Admin, while sign-ups are closed")

            # 5. A second person signs up with it and gets a space of their own.
            customer = browser.new_context().new_page()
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

            # 6. Who may sign up, the same on every page: invite only, a waiting list, open.
            tabs, button = offered(browser, url)
            assert tabs == ["Sign in", "Have an invite?"] and button == "Have an invite?", (tabs, button)
            stranger = browser.new_context().new_page()
            stranger.goto(url + "/auth/login")
            stranger.get_by_role("link", name="Have an invite?").click()
            stranger.wait_for_url(f"{url}/signup", timeout=15_000)
            code_field = stranger.get_by_label("Invite code")
            until(lambda: code_field.is_visible(), "the sign-up page's code field")
            assert code_field.get_attribute("required") is not None
            stranger.context.close()
            set_rule(operator, "early_access")
            tabs, button = offered(browser, url)
            assert tabs == ["Sign in", "Sign up"] and button == "Join the waiting list", (tabs, button)
            set_rule(operator, "open")
            tabs, button = offered(browser, url)
            assert tabs == ["Sign in", "Sign up"] and button == "Start for free", (tabs, button)
            set_rule(operator, "closed")
            print("PASS 6 who may sign up, said the same on the sign-in page, the landing and the sign-up page: "
                  "invite only (Have an invite?, the code field), a waiting list, open")
            browser.close()
    finally:
        stop(hub)
    print("M1 JOURNEY PASSED")
    return 0


if __name__ == "__main__":
    sys.exit(main())
