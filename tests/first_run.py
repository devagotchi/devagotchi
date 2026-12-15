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
