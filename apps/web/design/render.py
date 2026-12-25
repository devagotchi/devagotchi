#!/usr/bin/env python3
"""Render every board of the design canvas (apps/web/design/canvas) as a page and a picture, light and dark.

The canvas is the operator's review surface for the look (plan components.md, C0). Its
boards are `*.dc.html` files: the page's markup inside `<x-dc>`, its styles in `<helmet>`, and
`{{theme}}` where the theme class goes. This makes each one a plain page in apps/web/design/live
(not committed; `live/index.html` lists them, and VS Code's Live Preview shows them moving),
then screenshots it at the board's own width and height (canvas.json) into apps/web/design/shots,
so the boards can be looked at in an editor (apps/web/design/README.md) and reviewed in a pull
request. The pictures are WebP, encoded by Chromium itself: gradients and glass make a PNG
about five times larger, and every render is kept in git.

It also checks what a picture can hide:
- every board carries the same theme block (between `/* theme:` and `/* end theme */`), so
  the boards cannot drift apart;
- every piece of text on every page, in both themes, has WCAG AA contrast (4.5:1, or 3:1 for
  large text) against what is behind it, gradients and glass included;
- no board is taller than its frame on the canvas.
It exits 1 if any check fails, after writing every picture.

Needs Python Playwright with its Chromium (tests/requirements-browser.txt):

    python3 apps/web/design/render.py              # every board
    python3 apps/web/design/render.py Landing      # one board, by its file name
"""

import base64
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

# The page re-encodes its own screenshot as WebP (no image library needed).
WEBP = """async png => {
  const img = new Image();
  img.src = 'data:image/png;base64,' + png;
  await img.decode();
  const canvas = document.createElement('canvas');
  canvas.width = img.naturalWidth;
  canvas.height = img.naturalHeight;
  canvas.getContext('2d').drawImage(img, 0, 0);
  return canvas.toDataURL('image/webp', 0.92).split(',')[1];
}"""

# Each text node's colour against every colour that can be behind it: the backgrounds of its
# ancestors down to the first opaque one, composited, with each stop of a gradient or a glass
# taken as a possible ground (the worst one counts). Disabled controls are exempt, as in WCAG.
CONTRAST = r"""() => {
  const COLOR = /rgba?\([^)]*\)|color\(srgb[^)]*\)/g;
  const parse = s => {
    const srgb = s.startsWith('color(');
    const n = s.slice(s.indexOf('(') + 1, -1).replace('srgb', '').split(/[\s,\/]+/).filter(Boolean).map(Number);
    const k = srgb ? 255 : 1;
    return [n[0] * k, n[1] * k, n[2] * k, n.length > 3 ? n[3] : 1];
  };
  const over = (t, u) => [0, 1, 2].map(i => t[i] * t[3] + u[i] * (1 - t[3])).concat([1]);
  const lin = v => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; };
  const lum = c => 0.2126 * lin(c[0]) + 0.7152 * lin(c[1]) + 0.0722 * lin(c[2]);
  const ratio = (a, b) => { const x = lum(a), y = lum(b); return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05); };
  const layers = image => {  // the top-level comma-separated layers, bottom first
    const out = [];
    let depth = 0, from = 0;
    for (let i = 0; i < image.length; i++) {
      if (image[i] === '(') depth++;
      else if (image[i] === ')') depth--;
      else if (image[i] === ',' && depth === 0) { out.push(image.slice(from, i)); from = i + 1; }
    }
    out.push(image.slice(from));
    return out.reverse();
  };
  const grounds = el => {
    const chain = [];
    let opacity = 1;
    for (let e = el; e; e = e.parentElement) {
      const cs = getComputedStyle(e);
      opacity *= Number(cs.opacity);
      chain.push(cs);
      if (parse(cs.backgroundColor)[3] >= 1) break;
    }
    let bases = [[255, 255, 255, 1]];
    for (const cs of chain.reverse()) {
      const own = parse(cs.backgroundColor);
      bases = bases.map(b => over(own, b));
      if (cs.backgroundImage === 'none') continue;
      // An opaque layer covers all below it. The translucent layers (glows placed at different
      // corners) are each taken alone over what is below, not stacked on one another.
      let floor = bases, glows = [];
      for (const layer of layers(cs.backgroundImage)) {
        const stops = (layer.match(COLOR) || []).map(parse);
        if (stops.length && stops.every(s => s[3] >= 1)) { floor = stops; glows = []; }
        else glows = glows.concat(...stops.filter(s => s[3] > 0).map(s => floor.map(b => over(s, b))));
      }
      bases = floor.concat(glows);
    }
    return { bases, opacity };
  };
  const out = [];
  const seen = new Set();
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let n = walker.nextNode(); n; n = walker.nextNode()) {
    const el = n.parentElement;
    if (!n.data.trim() || !el || seen.has(el)) continue;
    seen.add(el);
    if (el.closest('svg, style, script, [disabled], [aria-disabled="true"]')) continue;
    const box = el.getBoundingClientRect();
    const cs = getComputedStyle(el);
    if (!box.width || !box.height || cs.visibility === 'hidden') continue;
    const size = parseFloat(cs.fontSize), weight = Number(cs.fontWeight);
    const need = size >= 24 || (size >= 18.66 && weight >= 700) ? 3 : 4.5;
    const { bases, opacity } = grounds(el);
    const fg = parse(cs.color);
    fg[3] *= opacity;
    let worst = Infinity, against = null;
    for (const b of bases) {
      const r = ratio(over(fg, b), b);
      if (r < worst) { worst = r; against = b; }
    }
    if (worst < need) out.push({
      text: n.data.trim().slice(0, 48), ratio: Math.round(worst * 100) / 100, need,
      fg: cs.color, bg: 'rgb(' + against.slice(0, 3).map(Math.round).join(', ') + ')',
    });
  }
  return out;
}"""


def theme_of(board: Path) -> str | None:
    """The shared theme block of a board, or None if it has none."""
    found = re.search(r"/\* theme:.*?/\* end theme \*/", board.read_text(encoding="utf-8"), re.S)
    return found.group(0) if found else None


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
        "body{margin:0;padding:40px;background:#ECF4E2;color:#11211A;font:16px/1.7 Inter,system-ui,sans-serif}"
        "a{color:#2B6A12;font-weight:600;margin-left:8px}"
        "</style></head><body><h1>Design boards</h1><ul>" + rows + "</ul></body></html>"
    )


def main() -> None:
    sys.stdout.reconfigure(errors="backslashreplace")  # a Windows console cannot print every sign
    canvas = json.loads((CANVAS / "canvas.json").read_text(encoding="utf-8"))
    wanted = set(sys.argv[1:])
    boards = [b for b in canvas["order"] if not wanted or b.removesuffix(".dc.html") in wanted]
    if wanted and len(boards) != len(wanted):
        sys.exit(f"no such board among {canvas['order']}")
    faults = 0
    first = canvas["order"][0]
    theme = theme_of(CANVAS / first)
    for board in canvas["order"]:
        if theme_of(CANVAS / board) != theme:
            print(f"THEME: {board}'s theme block is missing or differs from {first}'s")
            faults += 1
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
                out = SHOTS / f"{shot_name(board)}-{theme}.webp"
                png = page.screenshot(full_page=True, animations="disabled")
                tall = page.evaluate("document.documentElement.scrollHeight")
                low = page.evaluate(CONTRAST)
                out.write_bytes(base64.b64decode(page.evaluate(WEBP, base64.b64encode(png).decode())))
                page.close()
                note = f"  TALLER than its board ({tall} > {size['h']})" if tall > size["h"] else ""
                print(f"{out.relative_to(HERE.parent.parent)}{note}")
                for fault in low:
                    print(f"  CONTRAST {fault['ratio']} < {fault['need']}: \"{fault['text']}\" {fault['fg']} on {fault['bg']}")
                faults += len(low) + (tall > size["h"])
        browser.close()
    if faults:
        sys.exit(f"{faults} fault(s)")


if __name__ == "__main__":
    main()
