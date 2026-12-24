#!/usr/bin/env python3
"""One account that is staff and a customer, in a real browser (POA&M 316), from a fresh hosted hub.

Starts `devagotchi hub serve` as a fresh commercial install does: `auth.mode hub`, `tenancy.mode
multi`, sign-ups starting invite only, a stand-in mail server, on http://localhost (a secure
context) with an empty store, and the UI build the binary serves. Then:

1. The claim, from the link `devagotchi hub claim-link` prints: the built-in account's password,
   then the master account. Nothing is made for the owner by default: Cloud Admin lists no
   customer.
2. In Cloud Admin › Sign-ups › Invites the owner invites their own address: a plan, an
   early-adopter grant, the team's note (the site's words to start with, made their own) and two
   offers (50% off for three months, 20% off for life). The preview says what they receive, the
   note and the offers; sending it emails it to the stand-in mail server.
3. The link from the email opens the accept page signed in as the owner: it shows what they
   receive, the note and the offers, and accepts the invite into their own account.
4. Cloud Admin shows the invite emailed, opened, and taken by the owner, with what that made: their
   own space on the plan, the grant and both offers, read back from the database.
5. To and fro: the dashboard's avatar menu says it is the dashboard and goes to Cloud Admin;
   Cloud Admin's says it is Cloud Admin and goes back; each lands where it says, as one account.

Needs Python Playwright (tests/requirements-browser.txt) and a Postgres for the hub
(`DEVAGOTCHI_HUB_STORAGE_URL`, an empty database); locally:

    DEVAGOTCHI_HUB_STORAGE_URL=postgres://… python tests/account_browser.py --channel chrome \\
        --devagotchi "$PWD/target/debug/devagotchi"
"""

import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

from claim_browser import StandInSmtp, claim_in_browser, free_port, serve, stop, until, wait_ready

MASTER = {
    "first": "Ada", "last": "Lovelace", "username": "ada", "email": "ada@example.com",
    "password": "a quiet lantern by the orchard",
}
NOTE_START = "If you choose to accept this early access"


def session_of(page) -> dict:
    return page.evaluate("fetch('/api/v1/identity/session').then(r => r.json())")


def get(page, path: str) -> dict:
    return page.evaluate(f"fetch('{path}').then(r => r.json())")


def menu(page):
    """The avatar menu, opened."""
    page.get_by_role("button", name=re.compile(r"^Your menu, ")).click()
    return page.get_by_role("dialog")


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

    work = Path(tempfile.mkdtemp(prefix="account-browser-"))
    state, config = work / "state", work / "hub.json"
    port = free_port()
    url = f"http://localhost:{port}"
    smtp = StandInSmtp()
    config.write_text(json.dumps({
        "listen": f"127.0.0.1:{port}",
        "public_url": url,
        "auth": {"mode": "hub", "email": {"smtp_url": smtp.url, "from": "Hub <hub@hub.test>"}},
        "tenancy": {"mode": "multi"},
        "brokers": [],
        "grants": [],
    }))
    env = {**os.environ, "DEVAGOTCHI_HUB_SIGN_UP_START": "invite_only",
           "DEVAGOTCHI_HUB_TENANCY": "", "DEVAGOTCHI_HUB_OPERATORS": ""}
    hub = serve(args.devagotchi, state, config, work / "hub.log", env)
    try:
        wait_ready(url, hub, work / "hub.log")
        printed = subprocess.run(
            [args.devagotchi, "hub", "claim-link", "--state-dir", str(state), "--config", str(config)],
            capture_output=True, text=True, env=env, timeout=60,
        )
        assert printed.returncode == 0 and printed.stdout.strip(), printed.stderr
        link = printed.stdout.strip()

        with sync_playwright() as p:
            browser = p.chromium.launch(channel=args.channel)
            page = browser.new_context().new_page()

            # 1. The claim; nothing made for the owner by default.
            claim_in_browser(page, link, url, MASTER)
            me = session_of(page)
            assert me["signed_in"] and me["staff"] and not me["builtin"], me
            assert get(page, "/api/v1/tenancy/console")["customers"] == [], "no customer made by default"
            print("PASS 1 claimed: the owner is staff, and nothing was made for them by default")

            # 2. Invite their own address, with a note and two offers; preview, then send.
            page.goto(url + "/cloud/signups/invites")
            page.get_by_label("Who it is for").fill("Ada, myself")
            page.get_by_label("Their email").fill(MASTER["email"])
            note = page.get_by_label("A note from the team")
            until(lambda: note.input_value().startswith(NOTE_START), "the site's note, to start with")
            note.fill(note.input_value() + " Ada, this one is yours.")
            page.get_by_label("Plan it gives").select_option(label="Free")
            page.get_by_label(re.compile("early-adopter offer")).check()
            page.get_by_role("button", name="Add an offer").click()
            page.get_by_label("Offer 1, percent off").fill("50")
            page.get_by_label("Offer 1, months").fill("3")
            page.get_by_role("button", name="Add an offer").click()
            page.get_by_label("Offer 2, percent off").fill("20")
            page.get_by_label("Offer 2, for how long").select_option(label="For life")
            page.get_by_role("button", name="Preview the message").click()
            until(lambda: "What it says" in page.inner_text("main"), "the preview")
            said = page.inner_text("main")
            for words in ("50% off for your first 3 months", "20% off for life", "this one is yours",
                          "Free for early-adopters"):
                assert words in said, (words, said)
            sent = len(smtp.received)
            page.get_by_role("button", name="Send the invite").click()
            until(lambda: f"Emailed to {MASTER['email']}." in page.inner_text("main"), "the invite emailed")
            mail = until(lambda: smtp.received[-1] if len(smtp.received) > sent else None, "the invite's email")
            assert smtp.recipients[-1] == [MASTER["email"]], smtp.recipients
            for words in (NOTE_START, "this one is yours", "50% off for your first 3 months", "20% off for life"):
                assert words in mail, (words, mail)
            invite = re.search(rf"{re.escape(url)}/signup#invite=[0-9A-Z-]{{19}}", mail).group(0)
            print("PASS 2 the owner invited their own address: previewed, then emailed with the note, "
                  "what they receive and both offers (the stand-in received it)")

            # 3. The link from the email, signed in as the owner: accepted into their own account.
            page.goto("about:blank")
            page.goto(invite)
            until(lambda: "This invite is for your account" in page.inner_text("main"), "the accept page")
            shown = page.inner_text("main")
            for words in ("What you receive", "Your offers", "20% off for life", "this one is yours"):
                assert words in shown, (words, shown)
            page.get_by_role("button", name="Accept into my account").click()
            page.wait_for_url(lambda now: "/signup" not in now, timeout=15_000)
            print("PASS 3 the accept page showed what they receive, the note and the offers, and took the "
                  "invite into the owner's own account")

            # 4. Cloud Admin: emailed, opened, and what taking it made, read back.
            page.goto(url + "/cloud/signups/invites")
            until(lambda: "their own space, the hub's" in page.inner_text("main"), "what the invite made")
            listed = page.inner_text("main")
            for words in ("Emailed", "opened", "on Free", "free for early-adopters",
                          "50% off for your first 3 months", "20% off for life"):
                assert words in listed, (words, listed)
            rows = get(page, "/api/v1/tenancy/invites")["invites"]
            taken = [row for row in rows if row.get("email") == MASTER["email"]][0]
            made = taken["used_by"][0]["made"]
            assert made["home"] and made["plan"] == "free" and made["basis"] == "comped", made
            assert [o["duration"] for o in made["offers"]] == ["repeating", "forever"], made
            assert taken["sent_via"] == "email" and taken["opened_at"], taken
            print("PASS 4 Cloud Admin lists the invite emailed, opened and taken, with its plan, grant "
                  "and offers on the owner's own space, read back from the database")

            # 5. To and fro, one account.
            page.goto(url + "/home")
            until(lambda: "Welcome back" in page.inner_text("main"), "the owner's own Home")
            opened = menu(page)
            until(lambda: "In your dashboard" in opened.inner_text(), "the dashboard's menu says where it is")
            opened.get_by_role("link", name=re.compile("Cloud Admin")).click()
            page.wait_for_url(lambda now: "/cloud" in now, timeout=15_000)
            opened = menu(page)
            until(lambda: "In Cloud Admin" in opened.inner_text(), "Cloud Admin's menu says where it is")
            opened.get_by_role("link", name=re.compile("Back to my dashboard")).click()
            page.wait_for_url(lambda now: now.rstrip("/").endswith("/home"), timeout=15_000)
            until(lambda: "Welcome back" in page.inner_text("main"), "back on its own Home")
            assert session_of(page)["staff"], "the same account, staff and a customer"
            print("PASS 5 to and fro: each menu says the dashboard or Cloud Admin, and lands where it says")
            browser.close()
    finally:
        stop(hub)
    print("ACCOUNT BROWSER PASSED")
    return 0


if __name__ == "__main__":
    sys.exit(main())
