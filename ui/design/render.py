#!/usr/bin/env python3
"""Render every board of the design canvas (ui/design/canvas) to a PNG, light and dark.

The canvas is the operator's review surface for the look (plan components.md, C0). Its
boards are `*.dc.html` files: the page's markup inside `<x-dc>`, its styles in `<helmet>`, and
`{{theme}}` where the theme class goes. This makes each one a plain page at the board's own
width and height (canvas.json) and screenshots it into ui/design/shots, so the boards can be
looked at in an editor (ui/design/README.md) and their changes reviewed in a pull request.

Needs Python Playwright with its Chromium (tests/requirements-browser.txt):

    python3 ui/design/render.py              # every board
    python3 ui/design/render.py Landing      # one board, by its file name
"""

import json
import re
import sys
import tempfile
from pathlib import Path

from playwright.sync_api import sync_playwright

HERE = Path(__file__).resolve().parent
CANVAS = HERE / "canvas"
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


def main() -> None:
    canvas = json.loads((CANVAS / "canvas.json").read_text(encoding="utf-8"))
    wanted = set(sys.argv[1:])
    boards = [b for b in canvas["order"] if not wanted or b.removesuffix(".dc.html") in wanted]
    if wanted and len(boards) != len(wanted):
        sys.exit(f"no such board among {canvas['order']}")
    SHOTS.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as tmp, sync_playwright() as p:
        browser = p.chromium.launch()
        for board in boards:
            size = canvas["boards"][board]
            for theme in THEMES:
                page_file = Path(tmp) / f"{shot_name(board)}-{theme}.html"
                page_file.write_text(page_of(CANVAS / board, theme), encoding="utf-8")
                page = browser.new_page(viewport={"width": size["w"], "height": size["h"]})
                page.goto(page_file.as_uri(), wait_until="networkidle")
                out = SHOTS / f"{shot_name(board)}-{theme}.png"
                page.screenshot(path=str(out), full_page=True, animations="disabled")
                page.close()
                print(out.relative_to(HERE.parent.parent))
        browser.close()


if __name__ == "__main__":
    main()
