# The look, for review (components plan C0)

These are the screens the UI is being built towards, drawn before they are built so the
operator can approve the look first ([components.md](../../../.ai/ui/plans/components.md) C0,
rules U14 to U19 in [ui.md](../../../.ai/ui/patterns/ui.md)). Every board is shown light and dark,
in the operator's palette, never white and never plain black.

**The look:**
- **Palette:** spring `#CCFC93` leads, with mint `#68E4AD`, lime `#C5EF5D` and coral
  `#E66570` (the operator's, 2026-12-15; spring replaced ember).
- **Light:** grounds tinted from spring, under a spring wash. The signature gradient runs from
  spring into mint. Main actions are ink with spring text.
- **Dark:** a deep forest green, not black. The four colours at full strength, and main
  actions solid spring with ink text.
- **Flat vector 2.0:** flat fills, crisp vector shapes and one soft shadow step. The gradient
  is kept for brand moments: the mark, the passkey, the person's own chat bubble, the lock
  screen.
- **Glass, at times:** only on layers that float over the page (the assistant dock, the
  header, menus, toasts and phone notifications). It falls back to a solid surface when the
  browser or the person's settings ask for less transparency.
- **Fast:** everything is CSS gradients and inline SVG. There are no images.

**In VS Code:**

- **Pictures:** open this file and press `Ctrl+Shift+V` (Markdown preview), or click any
  picture in `shots/` to open it in the image viewer.
- **Moving:** run `render.py` once (below), open `live/index.html`, and press the Live Preview
  button at the top right of the editor (Microsoft's Live Preview extension,
  `ms-vscode.live-server`). The boards play inside VS Code, and a new render reloads them.
- **To comment:** the same boards are on the
  [design canvas](https://claude.ai/artifact/2U8CsyXCMiNHUnfLqcMNVG).

## Landing: the claims, shown working

AI apps flow into one hub address, the hub reaches machines that dial out (no open ports),
and anything that cannot be undone waits for an approval on the phone. Below it, the five
steps as they look, and the three claims.

![Landing, light](shots/landing-light.webp)
![Landing, dark](shots/landing-dark.webp)

## Home, in the one app shell

The live map (AI apps, the hub, each machine and what it is doing), the numbers that matter,
the machines, what happened, and the assistant dock on the right, on every signed-in page.

![Home, light](shots/main-light.webp)
![Home, dark](shots/main-dark.webp)

## Sign in

The passkey first ("last used", nothing to type), offered by the browser as soon as you type
in the name field; Google second; a password last. Beside it, the product working: AI apps,
the hub, the machines, and an approval waiting.

![Sign in, light](shots/sign-in-light.webp)
![Sign in, dark](shots/sign-in-dark.webp)

## In the chat: file, folder, terminal

One conversation in the AI app: it reads a file, runs the tests live, finds the failure and
fixes it with a change you can undo. Beside it the folder, a PDF, and the approval on your
phone.

![Chat cards, light](shots/chat-cards-light.webp)
![Chat cards, dark](shots/chat-cards-dark.webp)

## Components

Buttons (primary, brand, secondary, ghost, danger) and how they move, the theme switch,
search with `Ctrl K`, fields and switches, status, tooltip, a glass menu, a machine row,
elevation from flat to glass, the approval card, a glass toast, the palette with the shade of
each colour that text and lines use in each theme, the type, and the gradient.

![Components, light](shots/components-light.webp)
![Components, dark](shots/components-dark.webp)

## Known faults

None open from the last look (2026-12-15, after spring replaced ember). Found and fixed then,
by the checks in `render.py`:
- The offline machine was dimmed with opacity, which put its text below AA. It now has a
  dashed edge instead.
- A diff's "−" sign was too faint on its row.
- Landing's floating header pushed the whole page down, leaving a white strip above it.

Earlier: the dark "End session" button, dark ember text, and boards taller than their frames.

## Changing a board

The boards in `canvas/` are the source; the canvas is published from them.

1. Edit `canvas/<Board>.dc.html` (`canvas.json` holds each board's size and place). The
   theme block (between `/* theme:` and `/* end theme */`) is the same in every board: change
   it in all of them, or `render.py` refuses.
2. Render the pages and pictures again, every board or one:

   ```sh
   python3 apps/web/design/render.py
   python3 apps/web/design/render.py Landing
   ```

   It needs Python Playwright with its Chromium
   ([tests/requirements-browser.txt](../../../tests/requirements-browser.txt)).
   It exits with an error, after drawing every picture, when a board's theme block differs,
   a board is taller than its frame, or any text falls below WCAG AA against what is behind
   it (gradients and glass included).
3. Look at the new pictures, light and dark, before committing them.
