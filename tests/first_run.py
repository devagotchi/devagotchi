"""A hub's first accounts, for the tests: the claim (ADR 0020) over HTTP, and where a browser lands.

A hub whose config names no owner is claimed from its claim link (`devagotchi hub claim-link`
prints it, for the installing AI to paste to the person): the built-in account's password, then
the person's own master account, which owns the hub. A browser test claims it in the browser
(`claim_browser.claim_in_browser`); a test that drives the hub's pages over HTTP claims it here,
with the same two calls the claim page makes.

With the UI built in, a claim and an owner link land on /welcome, the page that finishes the
account (username, name, email; launch L12); without it, on /account. A test that goes on
with the account page skips finishing it, as a person may.
"""

import http.cookies
import json
import re
import subprocess
import urllib.error
import urllib.parse
import urllib.request


def landed(page, url, timeout=15_000):
    """Wait for /welcome or /account after a claim or an owner link, and end on /account."""
    page.wait_for_url(re.compile(rf"{re.escape(url)}/(welcome|account)$"), timeout=timeout)
    if page.url.endswith("/welcome"):
        page.goto(f"{url}/account")
        page.wait_for_url(f"{url}/account", timeout=timeout)


def finish(page, url, username, first, last, email, timeout=15_000):
    """Finish the account at /welcome, as its person does: the username, the name, the email
    (when it has none to sign in with) and the age. Cloud Admin and the app send an account
    without them there first (the profile gate, ADR 0020)."""
    page.goto(f"{url}/welcome")
    page.get_by_label("Username", exact=True).fill(username)
    page.get_by_label("First name", exact=True).fill(first)
    page.get_by_label("Last name", exact=True).fill(last)
    address = page.get_by_label("Email", exact=True)
    if address.is_editable():
        address.fill(email)
    page.get_by_label("Your age", exact=True).select_option("eighteen_or_older")
    page.get_by_role("button", name="Save and open my dashboard").click()
    page.wait_for_url(lambda now: not now.rstrip("/").endswith("/welcome"), timeout=timeout)


def claim_link(command: list, timeout: float = 60, env: dict | None = None) -> str:
    """The live claim link of an unclaimed hub, from `devagotchi hub claim-link` (`command`: that
    command with its `--state-dir` and `--config`, or the same run in the hub's container). It
    prints the link the hub printed when it started, while its hour lasts."""
    printed = subprocess.run(command, capture_output=True, text=True, timeout=timeout, env=env)
    assert printed.returncode == 0, printed.stderr
    link = printed.stdout.strip()
    assert re.fullmatch(r"https?://[^\s#]+/claim#[0-9A-Z-]{29}", link), link
    return link


def claim_over_http(link: str, person: dict, builtin: str, hub: str | None = None) -> str:
    """Claim the hub from `link` as its claim page does: the code and the built-in account's
    password (`POST /api/v1/identity/claim`, which signs in as the built-in account), then, signed
    in so, the person's master account (`POST /api/v1/identity/master`: `person` as
    `claim_browser.MASTER` holds one, 18 or older). Posted to `hub` (the link's own address unless
    named), from that address. Returns the master account's cookies, as a `Cookie` header."""
    address, code = link.split("/claim#", 1)
    hub = (hub or address).rstrip("/")
    headers = {"Origin": hub, "Sec-Fetch-Site": "same-origin", "Content-Type": "application/json"}

    def post(path: str, body: dict, cookie: str | None = None) -> tuple:
        request = urllib.request.Request(
            hub + path, data=json.dumps(body).encode(), method="POST",
            headers={**headers, **({"Cookie": cookie} if cookie else {})})
        try:
            with urllib.request.urlopen(request, timeout=30) as answer:
                return answer.status, answer.headers, answer.read().decode()
        except urllib.error.HTTPError as refused:
            return refused.code, refused.headers, refused.read().decode()

    def cookies(answer) -> str:
        jar = http.cookies.SimpleCookie()
        for value in answer.get_all("Set-Cookie") or []:
            jar.load(value)
        kept = [f"{name}={morsel.value}" for name, morsel in jar.items()
                if morsel.value and morsel["max-age"] != "0"]
        assert kept, "the hub set no session"
        return "; ".join(kept)

    status, answer, body = post("/api/v1/identity/claim", {"code": code, "password": builtin})
    assert status == 200 and json.loads(body)["state"] == "master", (status, body)
    status, answer, body = post("/api/v1/identity/master", {
        "username": person["username"], "email": person["email"],
        "first_name": person["first"], "last_name": person["last"],
        "password": person["password"], "age": "eighteen_or_older",
    }, cookies(answer))
    assert status == 200 and json.loads(body)["username"] == person["username"], (status, body)
    return cookies(answer)
