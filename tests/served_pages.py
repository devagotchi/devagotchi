"""The hub's pages as a browser holds them to their own security policy (POA&M 195), for the
browser tests to call on the pages they open.

The hub serves every page with a Content-Security-Policy that loads fonts, styles and scripts from
the hub alone (`apps/hub/src/ui/web/ui_build/http.rs`); Storybook runs without it, so a page that
breaks it shows only here. On each page:

- no policy refusal: none in the console, none as a `securitypolicyviolation` event;
- every font face the page's stylesheets declare loads (each asked for, so the ones the page does
  not use yet are proven too): none refused, none missing.

`watch(context)` before the context's first page; then `check(page, watched, url, path)`.
"""

WATCH = """
window.__policyRefusals = [];
document.addEventListener("securitypolicyviolation", (event) =>
  window.__policyRefusals.push(`${event.violatedDirective} ${event.blockedURI || "inline"}`));
"""

FACES = """async () => {
  const faces = [...document.fonts];
  await Promise.allSettled(faces.map((face) => face.load()));
  return faces.map((face) => ({ family: face.family, style: face.style, status: face.status }));
}"""


class Watched:
    """The policy refusals a context's pages wrote to the console."""

    def __init__(self):
        self.console: list[str] = []

    def heard(self, message) -> None:
        text = message.text
        if "Content Security Policy" in text or "Content-Security-Policy" in text:
            self.console.append(text[:240])


def watch(context) -> Watched:
    """Listen to every page of `context` for the policy's refusals, from its first script on."""
    watched = Watched()
    context.add_init_script(WATCH)
    context.on("console", watched.heard)
    return watched


def check(page, watched: Watched, url: str, path: str, faces: bool = True, ready=None) -> list:
    """Open `path` and hold it to the policy; `faces`: the page declares font faces (the app's
    pages do; a page of the hub's own may declare none). `ready(page)` waits for what it draws.
    The faces, as the page has them."""
    before = len(watched.console)
    page.goto(url + path)
    page.wait_for_load_state("load")
    if ready:
        ready(page)
    loaded = page.evaluate(FACES)
    if faces:
        assert loaded, f"{path}: the page declares no font face"
    refused = [face for face in loaded if face["status"] != "loaded"]
    assert not refused, f"{path}: font faces that did not load under the policy: {refused[:5]}"
    events = page.evaluate("window.__policyRefusals")
    said = watched.console[before:]
    assert not events and not said, f"{path}: the page's policy refused {events + said}"
    return loaded


def reaches_the_foot(page, selector: str) -> None:
    """The element `selector` (a side menu) runs at least to the window's foot."""
    bottom, height = page.evaluate(
        "s => [document.querySelector(s).getBoundingClientRect().bottom, innerHeight]", selector)
    assert bottom >= height - 1, f"{selector} stops at {bottom}px of a {height}px window"


def the_app_pages(page, browser, url: str, until, accept_ca: bool = False) -> None:
    """The app's pages a signed-in operator opens, and the pages before sign-in, held to the
    policy at 1280 by 900 (POA&M 195): Home, which offers the passkey with the shared button; the
    address page, inside the app's shell; Cloud Admin's Sign-ups; the landing, sign-in and sign-up.
    Both side menus reach the window's foot."""
    watched = watch(page.context)
    page.set_viewport_size({"width": 1280, "height": 900})
    check(page, watched, url, "/home",
          ready=lambda p: until(lambda: "Welcome back" in p.inner_text("main"), "Home"))
    assert page.get_by_role("button", name="Add a passkey").count() == 1, "the shared button"
    assert page.get_by_role("link", name="Add a passkey").count() == 0, "never a bare link"
    reaches_the_foot(page, "header.shell")
    check(page, watched, url, "/account/address",
          ready=lambda p: until(lambda: "Your address" in p.inner_text("main"), "the address page"))
    assert page.get_by_role("navigation", name="Hub").count() == 1, "the address page is in the app's shell"
    reaches_the_foot(page, "header.shell")
    check(page, watched, url, "/cloud/signups/waiting",
          ready=lambda p: until(lambda: "Who gets in" in p.inner_text("main"), "Sign-ups"))
    reaches_the_foot(page, "aside.side")
    check(page, watched, url, "/cloud/signups/invites",
          ready=lambda p: until(lambda: "Invites" in p.inner_text("main"), "Invites"))
    outside = browser.new_context(ignore_https_errors=accept_ca)
    seen = watch(outside)
    stranger = outside.new_page()
    check(stranger, seen, url, "/", faces=False)
    check(stranger, seen, url, "/auth/login", faces=False)
    check(stranger, seen, url, "/signup",
          ready=lambda p: until(lambda: "Invite code" in p.inner_text("main"), "the sign-up page"))
    outside.close()


def offered(browser, url: str, accept_ca: bool = False) -> tuple:
    """What a stranger is offered: the sign-in page's tabs, the landing's sign-up button (none when
    it has none) and the landing's first words."""
    context = browser.new_context(ignore_https_errors=accept_ca)
    page = context.new_page()
    page.goto(url + "/auth/login")
    tabs = page.locator("p.tabs a").all_inner_texts()
    page.goto(url + "/")
    buttons = page.locator("a.button.primary[href='/auth/login?tab=up']")
    button = buttons.first.inner_text() if buttons.count() else None
    lead = page.locator("p.lead").first.inner_text()
    context.close()
    return tabs, button, lead


def set_rule(page, mode: str) -> None:
    """The operator chooses who may sign up, as Cloud Admin's Sign-ups does."""
    status = page.evaluate(
        """mode => fetch('/api/v1/tenancy/sign-up', {method: 'POST',
             headers: {'content-type': 'application/json'}, body: JSON.stringify({mode})})
           .then(r => r.status)""",
        mode,
    )
    assert status == 200, (mode, status)
