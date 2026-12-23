"""After a claim or an owner's one-time link: where the browser lands, for the browser tests.

With the UI built in, a claim and an owner link land on /welcome, the page that finishes the
account (username, name, email; launch L12); without it, on /account. A test that goes on
with the account page skips finishing it, as a person may.
"""

import re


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
