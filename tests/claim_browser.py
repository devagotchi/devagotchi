#!/usr/bin/env python3
"""The first accounts in a real browser (ADR 0020, POA&M 87 and 109), from a fresh hosted hub.

Starts `devagotchi hub serve` as a fresh commercial install does: `auth.mode hub`, `tenancy.mode
multi`, sign-ups starting invite only (`DEVAGOTCHI_HUB_SIGN_UP_START=invite_only`, the flag `tenancy.sign_up`), on http://localhost (a
secure context) with an empty store, and the UI build the binary serves. Then:

1. `devagotchi hub claim-link` prints the claim link (stdout) and, beside it, what an AI does with
   it: paste it to the person now; theirs; once; one hour; not a secret.
1b. That link runs out before it is used (this hub's claim links live 60 seconds,
   `auth.tokens.claim_secs`, so the test can wait it out). The person opens the claim page with no
   code and asks "Email me a fresh claim link" (ADR 0020, amended 2026-12-23): it goes to the
   install's owner address only (`DEVAGOTCHI_HUB_OWNER_EMAIL`), a stand-in mail server receives it,
   and `claim-link` prints it as the newest. A second ask, naming another address, goes to the
   owner's too, beside the first. The rest of the claim uses the first link from the email, and
   claiming spends the second.
2. The link opens the claim page with the code filled in, and the code leaves the address bar.
3. Step 1: the built-in account's password, its strength drawn as it is typed (a weak one is
   refused by the hub, at the field).
4. Step 2: the operator's own sign-in (username, email, first and last name, password), with no
   age and no customer field (ADR 0020, amended 2026-12-25). It lands in Cloud Admin's setup
   guide, signed in as staff.
5. Signed out, the person signs in with their username; signed out again, with their email.
   Then they forget it: "Forgot password?" asks for a link, a stand-in mail server receives it,
   the link sets a new password, and the new one signs in.
6. In Cloud Admin › Sign-ups › Invites they make an invite; its link is shown once.
7. A second person opens the link in another browser while sign-ups are closed: under the age the
   plan asks is refused in plain words; then they sign up with every field and are let in.
8. Without an invite, a sign-up is refused while sign-ups are closed; the claim code is spent.

Needs Python Playwright (tests/requirements-browser.txt) and a Postgres for the hub
(`DEVAGOTCHI_HUB_STORAGE_URL`, an empty database). CI runs it on ubuntu-24.04 (`e2e`); locally:

    DEVAGOTCHI_HUB_STORAGE_URL=postgres://… python tests/claim_browser.py --channel chrome \\
        --devagotchi "$PWD/target/debug/devagotchi"
"""

import argparse
import email.policy
import json
import threading
import os
import re
import socket
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request
from pathlib import Path

BUILTIN_PASSWORD = "correct horse battery staple"
MASTER = {
    "first": "Ada", "last": "Lovelace", "username": "ada", "email": "ada@example.com",
    "password": "a quiet lantern by the orchard",
}
# The install's owner address (install.sh --owner-email): the only one a fresh claim link goes to.
OWNER_EMAIL = "owner@hub.test"
SECOND = {
    "first": "Grace", "last": "Hopper", "username": "grace", "email": "grace@example.com",
    "password": "the harbour lights at dawn",
}


class StandInSmtp:
    """A mail server for the test: plain SMTP on loopback, any AUTH accepted, every message kept as
    a mail program shows it: its plain-text body decoded (the hub's mail is written by lettre, which
    sends a line longer than 76 characters as quoted-printable)."""

    def __init__(self):
        self.received: list[str] = []
        # Each message's recipients, beside it in `received`.
        self.recipients: list[list[str]] = []
        self.lock = threading.Lock()
        self.server = socket.socket()
        self.server.bind(("127.0.0.1", 0))
        self.server.listen()
        self.url = f"smtp://127.0.0.1:{self.server.getsockname()[1]}?tls=none"
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        while True:
            try:
                connection, _ = self.server.accept()
            except OSError:
                return
            threading.Thread(target=self.talk, args=(connection,), daemon=True).start()

    def talk(self, connection):
        reader = connection.makefile("rb")
        send = lambda line: connection.sendall(line.encode() + b"\r\n")
        send("220 stand-in ESMTP")
        to: list[str] = []
        while True:
            line = reader.readline().decode(errors="replace").rstrip("\r\n")
            if not line:
                break
            upper = line.upper()
            if upper.startswith("EHLO"):
                connection.sendall(b"250-stand-in\r\n250 AUTH PLAIN\r\n")
            elif upper.startswith("AUTH"):
                send("235 ok")
            elif upper.startswith("RCPT TO"):
                to.append(line.split(":", 1)[1].strip().strip("<>").lower())
                send("250 ok")
            elif upper.startswith("MAIL FROM"):
                send("250 ok")
            elif upper == "DATA":
                send("354 go")
                body = []
                while True:
                    data = reader.readline().decode(errors="replace").rstrip("\r\n")
                    if data == ".":
                        break
                    # A line that starts with a dot came doubled (RFC 5321 4.5.2).
                    body.append(data[1:] if data.startswith("..") else data)
                message = email.message_from_string("\r\n".join(body), policy=email.policy.default)
                part = message.get_body(preferencelist=("plain",))
                with self.lock:
                    self.recipients.append(to)
                    self.received.append(part.get_content() if part else "\n".join(body))
                to = []
                send("250 queued")
            elif upper == "QUIT":
                send("221 bye")
                break
            else:
                send("502 no")
        connection.close()


# The ports Chrome refuses to load (Chromium's net/base/port_util.cc, "restricted ports"), those an
# operating system can hand out for port 0: a page or a redirect on one ends on Chrome's error
# page. Seen 2026-12-23 on a Windows machine whose dynamic range starts low (2049, NFS's).
CHROME_REFUSES = {1719, 1720, 1723, 2049, 3659, 4045, 4190, 5060, 5061, 6000, 6566,
                  6665, 6666, 6667, 6668, 6669, 6697, 10080}


def free_port() -> int:
    """A free loopback port a browser loads."""
    while True:
        with socket.socket() as s:
            s.bind(("127.0.0.1", 0))
            port = s.getsockname()[1]
        if port not in CHROME_REFUSES:
            return port


def wait_ready(url: str, process: subprocess.Popen, log: Path | None = None) -> None:
    deadline = time.time() + 30
    while time.time() < deadline:
        if process.poll() is not None:
            said = f":\n{log.read_text()}" if log and log.exists() else ""
            raise SystemExit(f"the hub exited with {process.returncode}{said}")
        try:
            with urllib.request.urlopen(url + "/healthz", timeout=1) as answer:
                if answer.status == 200:
                    return
        except OSError:
            time.sleep(0.2)
    raise SystemExit("the hub did not answer /healthz within 30 seconds")


def serve(devagotchi: str, state: Path, config: Path, log: Path, env: dict | None = None) -> subprocess.Popen:
    return subprocess.Popen(
        [devagotchi, "hub", "serve", "--state-dir", str(state), "--config", str(config)],
        stdout=subprocess.DEVNULL,
        stderr=open(log, "w"),
        env=env,
    )


def stop(hub: subprocess.Popen) -> None:
    hub.terminate()
    hub.wait(timeout=10)


def settled(page) -> str:
    """A passkey page's status line once it has finished a try (`#passkey-status`)."""
    deadline = time.time() + 15
    while time.time() < deadline:
        text = page.inner_text("#passkey-status")
        if text and not text.startswith(("Making", "Waiting")):
            return text
        time.sleep(0.1)
    raise SystemExit("the page never finished: " + page.inner_text("#passkey-status"))


def api(url: str, method: str, path: str, body: dict | None = None) -> tuple:
    """A call as the hub's own page makes it, signed out: (status, JSON)."""
    request = urllib.request.Request(
        url + path, data=None if body is None else json.dumps(body).encode(), method=method,
        headers={"Origin": url, "Sec-Fetch-Site": "same-origin", "Content-Type": "application/json"},
    )
    try:
        with urllib.request.urlopen(request, timeout=10) as answer:
            return answer.status, json.loads(answer.read() or b"null")
    except urllib.error.HTTPError as refused:
        return refused.code, json.loads(refused.read() or b"null")


def until(check, what: str, timeout: float = 15):
    deadline = time.time() + timeout
    while time.time() < deadline:
        found = check()
        if found:
            return found
        time.sleep(0.1)
    raise SystemExit(f"timed out waiting for: {what}")


def claim_in_browser(page, link: str, url: str, person: dict, builtin: str = BUILTIN_PASSWORD) -> None:
    """Claim a fresh hub as a person does from its claim link: the built-in account's password, then
    their own master account; ends signed in as that account, off the claim page. Other browser
    tests start from this."""
    page.goto(link)
    until(lambda: not page.evaluate("location.hash"), "the claim code left the address bar")
    page.get_by_label("Built-in account password").fill(builtin)
    page.get_by_role("button", name="Save the password and continue").click()
    page.get_by_label("First name").wait_for(timeout=15_000)
    fill_person(page, person, None, password_label="Your password")
    page.get_by_role("button", name=OPERATOR_SUBMIT).click()
    page.wait_for_url(lambda now: "/claim" not in now, timeout=20_000)


# The claim's second step's button: the operator's sign-in, then Cloud Admin.
OPERATOR_SUBMIT = "Make my sign-in and open Cloud Admin"


def fill_person(page, person: dict, age: str | None, password_label: str = "Password") -> None:
    """Fill a person's fields; `age` is a customer's answer, `None` for the claim's operator, who
    is asked none."""
    page.get_by_label("First name").fill(person["first"])
    page.get_by_label("Last name").fill(person["last"])
    page.get_by_label("Username").fill(person["username"])
    page.get_by_label("Email").fill(person["email"])
    page.get_by_label(password_label, exact=True).fill(person["password"])
    if age is not None:
        page.get_by_label("Your age").select_option(label=age)


def sign_out(page, url: str) -> None:
    answer = page.request.post(url + "/auth/logout", headers={"Origin": url}, max_redirects=0)
    assert answer.status in (303, 200), answer.status
    page.context.clear_cookies()


def sign_in(page, url: str, login: str, password: str) -> None:
    page.goto(url + "/auth/login")
    page.locator("form[action='/auth/password'] input[name='email']").fill(login)
    page.locator("form[action='/auth/password'] input[name='password']").fill(password)
    page.locator("form[action='/auth/password'] button[type='submit']").click()
    page.wait_for_url(lambda now: "/auth/login" not in now, timeout=15_000)
    session = page.evaluate("fetch('/api/v1/identity/session').then(r => r.json())")
    assert session["signed_in"] and not session["needs_profile"], session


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
    storage = os.environ.get("DEVAGOTCHI_HUB_STORAGE_URL")
    if not storage:
        raise SystemExit("set DEVAGOTCHI_HUB_STORAGE_URL to an empty Postgres database")

    work = Path(tempfile.mkdtemp(prefix="claim-browser-"))
    state, config = work / "state", work / "hub.json"
    port = free_port()
    url = f"http://localhost:{port}"
    smtp = StandInSmtp()
    config.write_text(json.dumps({
        "listen": f"127.0.0.1:{port}",
        "public_url": url,
        "auth": {"mode": "hub", "email": {"smtp_url": smtp.url, "from": "Hub <hub@hub.test>"},
                 # Claim links live a minute, the least the hub takes, so step 1b can wait one out.
                 "tokens": {"claim_secs": 60}},
        "tenancy": {"mode": "multi"},
        "brokers": [],
        "grants": [],
    }))
    env = {**os.environ, "DEVAGOTCHI_HUB_SIGN_UP_START": "invite_only",
           "DEVAGOTCHI_HUB_TENANCY": "", "DEVAGOTCHI_HUB_OPERATORS": "",
           "DEVAGOTCHI_HUB_OWNER_EMAIL": OWNER_EMAIL}
    hub = serve(args.devagotchi, state, config, work / "hub.log", env)
    try:
        wait_ready(url, hub, work / "hub.log")

        # 1. The command line hands out the link, and says what an AI does with it.
        printed = subprocess.run(
            [args.devagotchi, "hub", "claim-link", "--state-dir", str(state), "--config", str(config)],
            capture_output=True, text=True, env=env, timeout=60,
        )
        assert printed.returncode == 0, printed.stderr
        link = printed.stdout.strip()
        assert re.fullmatch(rf"{re.escape(url)}/claim#[0-9A-Z-]{{29}}", link), link
        said = printed.stderr
        for words in ("paste this link to the person", "one hour", "not a secret", "claim-link --new"):
            assert words in said, said
        log = (work / "hub.log").read_text()
        assert link in log and "paste this link to the person" in log, "the hub's log says the same"
        card = json.loads(urllib.request.urlopen(url + "/.well-known/devagotchi.json").read())
        assert card["claim"] == f"{url}/claim" and "paste it to the person" in card["claim_ai"], card
        assert "#" not in json.dumps(card["claim"]), "the public card never carries the code"
        assert card["sign_up"] == "closed", card
        print("PASS claim-link prints the link and tells the AI to paste it to the person now")

        with sync_playwright() as p:
            browser = p.chromium.launch(channel=args.channel)
            context = browser.new_context()
            page = context.new_page()

            # 1b. The link the AI pasted runs out before it is used: it lives a minute here, until
            # the time the hub keeps beside it (`<state>/claim.code`: the code, then when it ends).
            pasted = link
            kept_code, ends = (state / "claim.code").read_text().split()[:2]
            assert kept_code == pasted.split("#", 1)[1], "the kept code is the pasted one"
            time.sleep(max(0.0, int(ends) + 2 - time.time()))
            status, body = api(url, "POST", "/api/v1/identity/claim",
                               {"code": pasted.split("#", 1)[1], "password": BUILTIN_PASSWORD})
            assert (status, body["error"]["code"]) == (403, "wrong_code"), (status, body)
            # The claim page, opened with no code, emails a fresh one to the install's owner
            # address, and only there.
            page.goto(url + "/claim")
            page.get_by_text("No link, or it expired?").wait_for(timeout=15_000)
            assert OWNER_EMAIL not in page.inner_text("main"), "the owner's address is never shown"
            page.get_by_role("button", name="Email me a fresh claim link").click()
            until(lambda: "Check your email" in page.inner_text("main")
                  and "If this hub has an owner address, a link is on its way" in page.inner_text("main"),
                  "the fresh link asked for")
            mail = until(lambda: smtp.received[-1] if smtp.received else None, "the stand-in received the claim mail")
            assert smtp.recipients[-1] == [OWNER_EMAIL], smtp.recipients
            fresh = re.search(rf"{re.escape(url)}/claim#[0-9A-Z-]{{29}}", mail).group(0)
            assert fresh != pasted, "a new link, not the one the AI was handed"
            again = subprocess.run(
                [args.devagotchi, "hub", "claim-link", "--state-dir", str(state), "--config", str(config)],
                capture_output=True, text=True, env=env, timeout=60,
            )
            assert again.returncode == 0 and again.stdout.strip() == fresh, (again.stdout, again.stderr)
            # A second ask, naming another address: it goes to the owner's, beside the first.
            status, body = api(url, "POST", "/api/v1/identity/claim/mail", {"to": "mallory@example.com"})
            assert status == 200 and body == {"minutes": 1}, (status, body)
            until(lambda: len(smtp.received) >= 2, "the second claim mail")
            assert smtp.recipients[-1] == [OWNER_EMAIL], smtp.recipients
            second_link = re.search(rf"{re.escape(url)}/claim#[0-9A-Z-]{{29}}", smtp.received[-1]).group(0)
            assert second_link not in (fresh, pasted), second_link
            link = fresh
            print("PASS the pasted link expired; a fresh one by email from the claim page, to the owner's "
                  "address only, claim-link prints it; a second ask adds another beside it")

            # 2-3. The link from the email fills the code; a weak built-in password is refused at its
            # field. As from the email: a page load of its own.
            page.goto("about:blank")
            page.goto(link)
            until(lambda: not page.evaluate("location.hash"), "the claim code left the address bar")
            assert page.url == f"{url}/claim", page.url
            assert len(page.get_by_label("Claim code").input_value()) == 29
            page.get_by_label("Built-in account password").fill("password123")
            assert "Too weak" in page.inner_text("main")
            page.get_by_role("button", name="Save the password and continue").click()
            until(lambda: "one of the most common" in page.inner_text("main"), "the weak password refused")
            page.get_by_label("Built-in account password").fill(BUILTIN_PASSWORD)
            until(lambda: "Strength: Strong" in page.inner_text("main"), "the strength meter")
            page.get_by_role("button", name="Save the password and continue").click()
            page.get_by_label("First name").wait_for(timeout=15_000)
            print("PASS step 1: the code from the link and the built-in password, its strength shown")

            # 4. The operator's own sign-in: what staff need, no age; then Cloud Admin's setup guide.
            assert page.get_by_label("Your age").count() == 0, "the claim asks the operator no age"
            fill_person(page, MASTER, None, password_label="Your password")
            page.get_by_role("button", name=OPERATOR_SUBMIT).click()
            page.wait_for_url(lambda now: "/cloud/overview/setup" in now, timeout=20_000)
            session = page.evaluate("fetch('/api/v1/identity/session').then(r => r.json())")
            assert session["signed_in"] and session["staff"] and not session["builtin"], session
            assert not session["needs_profile"], session
            status, body = api(url, "POST", "/api/v1/identity/claim/mail", None)
            assert (status, body["error"]["code"]) == (409, "claimed"), (status, body)
            print("PASS step 2: the operator's sign-in made, no age asked, landed in Cloud Admin's setup guide as staff")

            # 5. Signed out, in with the username; out again, in with the email.
            sign_out(page, url)
            sign_in(page, url, MASTER["username"], MASTER["password"])
            print("PASS signed in with the username")
            sign_out(page, url)
            sign_in(page, url, MASTER["email"], MASTER["password"])
            print("PASS signed in with the email")

            # 5b. Forgotten: a link by email, a new password, signed in with it.
            sign_out(page, url)
            page.goto(url + "/auth/login")
            page.get_by_role("link", name=re.compile("Forgot", re.I)).first.click()
            page.wait_for_url(f"{url}/reset", timeout=15_000)
            page.get_by_label("Email or username").fill(MASTER["username"])
            sent = len(smtp.received)
            page.get_by_role("button", name="Email me a link").click()
            until(lambda: "Check your email" in page.inner_text("main"), "the link asked for")
            mail = until(lambda: smtp.received[-1] if len(smtp.received) > sent else None,
                         "the stand-in received the mail")
            reset_link = re.search(rf"{re.escape(url)}/reset#dgl_[A-Za-z0-9_-]+", mail).group(0)
            # As from the email: a page load of its own, not a change of this page's fragment.
            page.goto("about:blank")
            page.goto(reset_link)
            until(lambda: not page.evaluate("location.hash"), "the reset token left the address bar")
            MASTER["password"] = "the evening tide comes in slow"
            page.get_by_label("New password").fill(MASTER["password"])
            page.get_by_role("button", name="Save my new password").click()
            until(lambda: "Your password is changed" in page.inner_text("main"), "the new password saved")
            sign_in(page, url, MASTER["username"], MASTER["password"])
            print("PASS forgot the password: a link by email (the stand-in received it), a new one, signed in with it")

            # 6. Cloud Admin › Sign-ups › Invites: one invite, its link shown once.
            page.goto(url + "/cloud/signups/invites")
            page.get_by_label("Who it is for").fill("For Grace")
            page.get_by_role("button", name="Make the invite").click()
            until(lambda: "Invite made" in page.inner_text("main"), "the invite made")
            invite_link = until(
                lambda: re.search(rf"{re.escape(url)}/signup#invite=[0-9A-Z-]{{19}}", page.inner_text("main")),
                "the invite's link shown").group(0)
            assert "Sign-up is invite only" in page.inner_text("main"), "a fresh commercial install starts closed"
            print("PASS an invite made in Cloud Admin, its link shown once")

            # 7. A second person, in another browser, while sign-ups are closed.
            other = browser.new_context().new_page()
            other.goto(invite_link)
            until(lambda: not other.evaluate("location.hash"), "the invite left the address bar")
            until(lambda: "This invite works." in other.inner_text("main"), "the invite checked")
            fill_person(other, SECOND, "I am under 16")
            other.get_by_role("button", name="Make my account").click()
            until(lambda: "16 or older" in other.inner_text("main") and "Nothing was saved" in other.inner_text("main"),
                  "someone under the age the plan asks refused")
            other.get_by_label("Your age").select_option(label="I am 18 or older")
            other.get_by_role("button", name="Make my account").click()
            other.wait_for_url(lambda now: "/signup" not in now, timeout=20_000)
            second = other.evaluate("fetch('/api/v1/identity/session').then(r => r.json())")
            assert second["signed_in"] and not second["staff"] and not second["needs_profile"], second
            print("PASS a second person signed up with the invite while sign-ups are closed (under 16 refused)")

            page.reload()
            until(lambda: "grace" in page.inner_text("main") and "Used up" in page.inner_text("main"),
                  "Cloud Admin shows who used the invite")
            print("PASS Cloud Admin shows the invite used up, by grace")
            browser.close()

        # 8. Without an invite nobody signs up while closed; the claim code is spent.
        status, body = api(url, "POST", "/api/v1/identity/sign-up", {"person": {
            "username": "alan", "email": "alan@example.com", "first_name": "Alan", "last_name": "Turing",
            "password": "the bombe at bletchley park", "age": "eighteen_or_older"}, "invite": None})
        assert (status, body["error"]["code"]) == (403, "sign_up_closed"), (status, body)
        for spent in (link, second_link, pasted):
            status, body = api(url, "POST", "/api/v1/identity/claim",
                               {"code": spent.split("#", 1)[1], "password": BUILTIN_PASSWORD})
            assert (status, body["error"]["code"]) == (409, "claimed"), (spent, status, body)
        print("PASS closed sign-ups refuse a stranger without an invite; every claim code is spent")
    finally:
        stop(hub)

    hub = serve(args.devagotchi, state, config, work / "restart.log", env)
    try:
        wait_ready(url, hub, work / "restart.log")
        assert "/claim#" not in (work / "restart.log").read_text(), "a claimed hub prints no code"
        print("PASS a claimed hub prints no claim code when it restarts")
    finally:
        stop(hub)
    print("CLAIM BROWSER PASSED")
    return 0


if __name__ == "__main__":
    sys.exit(main())
