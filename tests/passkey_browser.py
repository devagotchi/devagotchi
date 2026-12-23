#!/usr/bin/env python3
"""The hub's own sign-in in a real browser after its claim (ADR 0020): Chromium with a virtual passkey.

Starts `devagotchi hub serve` in `auth.mode hub` on http://localhost (a secure context, so
WebAuthn works without TLS), claims it as a person does from the link `devagotchi hub claim-link`
prints (the built-in account's password, then their own master account), and drives Chromium with
the Chrome DevTools virtual authenticator (a platform passkey with user verification). It checks
what the Rust tests cannot: that the hub's own script (`/assets/passkey.js`) and the browser's
WebAuthn API agree, and that the ways back in ADR 0020 keeps work from the server.

1. The claim: the master account is signed in, and Home offers a passkey (none signs it in yet).
   Home's offer leads to the account page's Passkeys, where the session that just signed in adds
   one (ADR 0020 point 6, the step-up: a credential proved in the last few minutes; registration
   excludes the account's passkeys); the page lists it, Home stops offering one, and the account
   page removes it again (its password still signs it in).
2. The server's one-time link for the master account (`devagotchi hub owner`, `/owner#…`) makes
   its passkey and signs in; the token leaves the address bar; the account page says who is
   signed in and that they own the hub.
3. Signing out ends the session; the sign-in page signs back in with the passkey alone.
4. The spent link no longer works.
5. `hub owner --replace` works on the device that already holds the master account's passkey.
6. A replacement link sets a local password instead (`/owner/password`), and the username signs
   in with it.
7. The built-in account (username admin) signs in with the password chosen on the claim page and,
   like every account (ADR 0020: MFA is offered to every account), adds a passkey from its account
   page in that fresh session;
   `devagotchi hub builtin-password --password-stdin` on the server sets a new one (its only
   reset): the session it had ends, the old password is refused, and the new one signs in.

Needs Python Playwright (tests/requirements-browser.txt) and a Postgres for the hub
(`DEVAGOTCHI_HUB_STORAGE_URL`, an empty database). CI runs it on ubuntu-24.04 (`e2e`); locally:

    DEVAGOTCHI_HUB_STORAGE_URL=postgres://… python3 tests/passkey_browser.py --channel chrome \\
        --devagotchi "$PWD/target/debug/devagotchi"
"""

import argparse
import json
import os
import subprocess
import sys
import tempfile
from pathlib import Path

from claim_browser import BUILTIN_PASSWORD, claim_in_browser, free_port, serve, stop, until, wait_ready
from first_run import claim_link, landed

MASTER = {
    "first": "Jesse", "last": "Example", "username": "jesse", "email": "jesse@example.com",
    "password": "a lantern by the quiet orchard",
}
SHOWN = f"{MASTER['first']} {MASTER['last']}"


def password_sign_in(page, url: str, login: str, password: str, return_to: str = "/account") -> None:
    """The sign-in page's password form, with `login` (a username or an email)."""
    page.goto(f"{url}/auth/login?return_to={return_to}")
    page.fill("form[action='/auth/password'] input[name='email']", login)
    page.fill("form[action='/auth/password'] input[name='password']", password)
    page.click("form[action='/auth/password'] button[type='submit']")


def session(page, url: str) -> dict:
    """Who the browser is signed in as, with its cookies (the hub's own pages, /account among
    them, allow no script a fetch)."""
    return page.context.request.get(f"{url}/api/v1/identity/session").json()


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

    work = Path(tempfile.mkdtemp(prefix="passkey-browser-"))
    state, config = work / "state", work / "hub.json"
    port = free_port()
    url = f"http://localhost:{port}"
    config.write_text(json.dumps({
        "listen": f"127.0.0.1:{port}",
        "public_url": url,
        "auth": {"mode": "hub"},
        "brokers": [],
        "grants": [],
    }))
    def on_host(command: str, *more: str) -> list:
        """`devagotchi hub <command>` on the hub's host, as its operator runs it."""
        return [args.devagotchi, "hub", command, "--state-dir", str(state), "--config", str(config), *more]

    def host(command: str, *more: str, given: str | None = None) -> str:
        ran = subprocess.run(on_host(command, *more), input=given, capture_output=True, text=True,
                             timeout=60)
        assert ran.returncode == 0, ran.stderr
        return ran.stdout.strip()

    hub = serve(args.devagotchi, state, config, work / "hub.log")
    try:
        wait_ready(url, hub, work / "hub.log")
        link = claim_link(on_host("claim-link"))

        with sync_playwright() as p:
            browser = p.chromium.launch(channel=args.channel)
            page = browser.new_context().new_page()
            cdp = page.context.new_cdp_session(page)
            cdp.send("WebAuthn.enable")
            cdp.send("WebAuthn.addVirtualAuthenticator", {"options": {
                "protocol": "ctap2", "transport": "internal", "hasResidentKey": True,
                "hasUserVerification": True, "isUserVerified": True,
                "automaticPresenceSimulation": True,
            }})

            # 1. The claim; Home offers a passkey, which nothing requires.
            claim_in_browser(page, link, url, MASTER)
            signed = session(page, url)
            assert signed["signed_in"] and not signed["builtin"], signed
            until(lambda: "Add a passkey" in page.inner_text("main"), "Home offers a passkey")
            print("PASS the claim: the master account is signed in, and Home offers a passkey")

            # 1b. Home's offer leads to the account page, where this fresh session adds a passkey;
            # it is listed, Home stops offering one, and the page removes it again.
            page.get_by_role("link", name="Add a passkey").click()
            page.wait_for_url(f"{url}/account#passkeys")
            assert page.locator("#passkeys").count() == 1, page.inner_text("main")
            assert "No passkey yet" in page.inner_text("main"), page.inner_text("main")
            page.click("#passkey-add")
            page.wait_for_url(f"{url}/account?passkeys=added", timeout=15_000)
            text = page.inner_text("main")
            assert "Your passkey is added" in text, text
            assert page.locator("table.passkeys tbody tr").count() == 1, text
            page.goto(f"{url}/home")
            until(lambda: "Reading your hub" not in page.inner_text("main")
                  and f"Welcome back, {MASTER['first']}" in page.inner_text("main"), "Home is read")
            assert "nobody can phish it" not in page.inner_text("main"), "Home still offers a passkey"
            page.goto(f"{url}/account#passkeys")
            page.click("table.passkeys button[type='submit']")
            page.wait_for_url(f"{url}/account?passkeys=removed#passkeys", timeout=15_000)
            text = page.inner_text("main")
            assert "The passkey is removed" in text and "No passkey yet" in text, text
            print("PASS the account page adds a passkey from a fresh sign-in, lists it, and removes it")

            # 2. The server's link for the master account makes its passkey and signs in.
            owner_link = host("owner")
            assert owner_link.startswith(f"{url}/owner#dgl_"), owner_link
            page.goto(owner_link)
            until(lambda: not page.evaluate("location.hash"), "the token left the address bar")
            assert page.url == f"{url}/owner", f"the token stayed in the address bar: {page.url}"
            page.click("#passkey-register")
            landed(page, url)
            text = page.inner_text("main")
            assert f"Signed in as {SHOWN}" in text and "You own this hub" in text, text
            print("PASS the server's link made the master account's passkey and signed in")

            # 3. Sign out, then sign in with the passkey alone.
            page.click("header form button")
            page.wait_for_url(f"{url}/signed-out")
            page.goto(f"{url}/account")
            page.wait_for_url(f"{url}/auth/login?return_to=/account")
            page.locator("details.ways summary").click()
            page.click("#passkey-sign-in")
            page.wait_for_url(f"{url}/account", timeout=15_000)
            assert f"Signed in as {SHOWN}" in page.inner_text("main")
            print("PASS signed out, then back in with the passkey")

            # 4. The spent link no longer works.
            page.goto(owner_link)
            page.click("#passkey-register")
            until(
                lambda: page.inner_text("#passkey-status")
                and not page.inner_text("#passkey-status").startswith(("Making", "Waiting")),
                "the page finished trying the spent link",
            )
            status = page.inner_text("#passkey-status")
            assert "timed out or was already used" in status, status
            print("PASS the spent link is refused")

            # 5. --replace on the device that already holds the passkey: it makes the new one
            # in place of the old, and signs in with it.
            page.goto(host("owner", "--replace"))
            page.click("#passkey-register")
            try:
                landed(page, url)
            except Exception:
                raise SystemExit("--replace did not sign in: " + page.inner_text("#passkey-status"))
            page.click("header form button")
            page.wait_for_url(f"{url}/signed-out")
            # The account page named, as step 3 does: a sign-in that names nowhere lands by
            # role since 2026-12-16 (commercial-launch 1.4), which its own tests hold.
            page.goto(f"{url}/auth/login?return_to=/account")
            page.locator("details.ways summary").click()
            page.click("#passkey-sign-in")
            page.wait_for_url(f"{url}/account", timeout=15_000)
            print("PASS --replace works on the device that held the old passkey")

            # 6. A replacement link sets a local password instead of a passkey, without
            # WebAuthn, OAuth or SMTP; the username signs in with it.
            MASTER["password"] = "a new password from the server's link"
            page.goto(host("owner", "--replace"))
            page.click("#owner-password-link")
            page.wait_for_url(f"{url}/owner/password")
            until(lambda: not page.evaluate("location.hash"), "owner link left the address bar")
            page.fill('input[name="email"]', MASTER["email"])
            page.fill('input[name="password"]', MASTER["password"])
            page.click("#owner-password-submit")
            landed(page, url)
            assert f"Signed in as {SHOWN}" in page.inner_text("main")
            page.click("header form button")
            page.wait_for_url(f"{url}/signed-out")
            password_sign_in(page, url, MASTER["username"], MASTER["password"])
            page.wait_for_url(f"{url}/account", timeout=15_000)
            assert "You own this hub" in page.inner_text("main")
            print("PASS the server's link sets a local password; the username signs in with it")

            # 7. The built-in account: the password chosen on the claim page signs it in;
            # the server alone sets a new one, which ends its sessions.
            builtin = browser.new_context().new_page()
            builtin_cdp = builtin.context.new_cdp_session(builtin)
            builtin_cdp.send("WebAuthn.enable")
            builtin_cdp.send("WebAuthn.addVirtualAuthenticator", {"options": {
                "protocol": "ctap2", "transport": "internal", "hasResidentKey": True,
                "hasUserVerification": True, "isUserVerified": True,
                "automaticPresenceSimulation": True,
            }})
            password_sign_in(builtin, url, "admin", BUILTIN_PASSWORD)
            builtin.wait_for_url(f"{url}/account", timeout=15_000)
            was = session(builtin, url)
            assert was["signed_in"] and was["builtin"], was
            text = builtin.inner_text("main")
            assert "reset only on the server" in text, text
            builtin.click("#passkey-add")
            builtin.wait_for_url(f"{url}/account?passkeys=added", timeout=15_000)
            assert builtin.locator("table.passkeys tbody tr").count() == 1, builtin.inner_text("main")
            print("PASS the built-in account adds a passkey from its account page, as every account does")
            said = host("builtin-password", "--password-stdin", given="the spare key kept apart\n")
            assert "sessions ended" in said, said
            builtin.goto(f"{url}/account")
            builtin.wait_for_url(f"{url}/auth/login?return_to=/account")
            assert not session(builtin, url)["signed_in"], "the built-in account's session ended"
            password_sign_in(builtin, url, "admin", BUILTIN_PASSWORD)
            # The form's answer is the sign-in page again, with why.
            builtin.wait_for_url(f"{url}/auth/password", timeout=15_000)
            assert not session(builtin, url)["signed_in"], "the old built-in password refused"
            password_sign_in(builtin, url, "admin", "the spare key kept apart")
            builtin.wait_for_url(f"{url}/account", timeout=15_000)
            now = session(builtin, url)
            assert now["signed_in"] and now["builtin"], now
            print("PASS the built-in account's password is reset from the server: its session ended, "
                  "the old one refused, the new one signs in")
            browser.close()
    finally:
        stop(hub)
    print("PASSKEY BROWSER PASSED")
    return 0


if __name__ == "__main__":
    sys.exit(main())
