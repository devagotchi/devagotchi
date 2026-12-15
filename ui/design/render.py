#!/usr/bin/env python3
"""Render every board of the design canvas (ui/design/canvas) as a page and a PNG, light and dark.

The canvas is the operator's review surface for the look (plan components.md, C0). Its
boards are `*.dc.html` files: the page's markup inside `<x-dc>`, its styles in `<helmet>`, and
`{{theme}}` where the theme class goes. This makes each one a plain page in ui/design/live
(not committed; `live/index.html` lists them, and VS Code's Live Preview shows them moving),
then screenshots it at the board's own width and height (canvas.json) into ui/design/shots,
so the boards can be looked at in an editor (ui/design/README.md) and reviewed in a pull
request.

Needs Python Playwright with its Chromium (tests/requirements-browser.txt):

    python3 ui/design/render.py              # every board
    python3 ui/design/render.py Landing      # one board, by its file name
"""

import json
import re
import sys
from pathlib import Path

from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
CANVAS = HERE / "canvas"
LIVE = HERE / "live"
SHOTS = HERE / "shots"
THEMES = ("light", "dark")


def page_of(board: Path, theme: str) -> str:
    """The board as a plain HTML page in the given theme."""
    text = board.read_text(encoding="utf-8")
    body = re.search(r"<x-dc>(.*)</x-dc>", text, re.S).group(1)
    helmet = re.search(r"<helmet>(.*?)</helmet>", body, re.S).group(1)
    body = re.sub(r"<helmet>.*?</helmet>", "", body, flags=re.S).replace("{{theme}}", theme)
    return f"<!doctype html><html><head><meta charset='utf-8'>{helmet}</head><body>{body}</body></html>"


def shot_name(board: str) -> str:
    """`ChatCards.dc.html` becomes `chat-cards`."""
    stem = board.removesuffix(".dc.html")
    return re.sub(r"(?<!^)(?=[A-Z])", "-", stem).lower()


def index_of(canvas: dict) -> str:
    """A page that links every board's live page, light and dark."""
    rows = "".join(
        f"<li><b>{canvas['boards'][b].get('title', b)}</b>"
        + "".join(f" <a href='{shot_name(b)}-{t}.html'>{t}</a>" for t in THEMES)
        + "</li>"
        for b in canvas["order"]
    )
    return (
        "<!doctype html><html><head><meta charset='utf-8'><title>Design boards</title><style>"
        "body{margin:0;padding:40px;background:#F1EAE4;color:#22160F;font:16px/1.7 Inter,system-ui,sans-serif}"
        "a{color:#A8370B;font-weight:600;margin-left:8px}"
        "</style></head><body><h1>Design boards</h1><ul>" + rows + "</ul></body></html>"
    )


def main() -> None:
    canvas = json.loads((CANVAS / "canvas.json").read_text(encoding="utf-8"))
    wanted = set(sys.argv[1:])
    boards = [b for b in canvas["order"] if not wanted or b.removesuffix(".dc.html") in wanted]
    if wanted and len(boards) != len(wanted):
        sys.exit(f"no such board among {canvas['order']}")
    LIVE.mkdir(exist_ok=True)
    SHOTS.mkdir(exist_ok=True)
    (LIVE / "index.html").write_text(index_of(canvas), encoding="utf-8")
    with sync_playwright() as p:
        browser = p.chromium.launch()
        for board in boards:
            size = canvas["boards"][board]
            for theme in THEMES:
                page_file = LIVE / f"{shot_name(board)}-{theme}.html"
                page_file.write_text(page_of(CANVAS / board, theme), encoding="utf-8")
                page = browser.new_page(viewport={"width": size["w"], "height": size["h"]})
                page.goto(page_file.as_uri(), wait_until="networkidle")
                out = SHOTS / f"{shot_name(board)}-{theme}.png"
                page.screenshot(path=str(out), full_page=True, animations="disabled")
                tall = page.evaluate("document.documentElement.scrollHeight")
                page.close()
                note = f"  TALLER than its board ({tall} > {size['h']})" if tall > size["h"] else ""
                print(f"{out.relative_to(HERE.parent.parent)}{note}")
        browser.close()


if __name__ == "__main__":
    main()
