# The look, for review (components plan C0)

These are the screens the UI is being built towards, drawn before they are built so the
operator can approve the look first ([components.md](../../.ai/dev/plans/components.md) C0,
rules U14 to U19 in [ui.md](../../.ai/patterns/ui.md)). Every board is shown light and dark,
in the operator's palette, never white.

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

![Landing, light](shots/landing-light.png)
![Landing, dark](shots/landing-dark.png)

## Home, in the one app shell

The live map (AI apps, the hub, each machine and what it is doing), the numbers that matter,
the machines, what happened, and the assistant dock on the right, on every signed-in page.

![Home, light](shots/main-light.png)
![Home, dark](shots/main-dark.png)

## Sign in

The passkey first ("last used", nothing to type), offered by the browser as soon as you type
in the name field; Google second; a password last. Beside it, the product working: AI apps,
the hub, the machines, and an approval waiting.

![Sign in, light](shots/sign-in-light.png)
![Sign in, dark](shots/sign-in-dark.png)

## In the chat: file, folder, terminal

One conversation in the AI app: it reads a file, runs the tests live, finds the failure and
fixes it with a change you can undo. Beside it the folder, a PDF, and the approval on your
phone.

![Chat cards, light](shots/chat-cards-light.png)
![Chat cards, dark](shots/chat-cards-dark.png)

## Components

Buttons and how they move, the theme switch, search with `Ctrl K`, fields, status, tooltip,
menu, a machine row, elevation, the approval card, a toast, the palette and the type.

![Components, light](shots/components-light.png)
![Components, dark](shots/components-dark.png)

## Known faults

None open from the last look (2026-12-15). Fixed then: the dark "End session" button and
dark ember text (links now use `--link`, a lighter ember in dark), and boards taller than
their frames (`render.py` now says when one is).

## Changing a board

The boards in `canvas/` are the source; the canvas is published from them.

1. Edit `canvas/<Board>.dc.html` (`canvas.json` holds each board's size and place).
2. Render the pages and pictures again, every board or one:

   ```sh
   python3 ui/design/render.py
   python3 ui/design/render.py Landing
   ```

   It needs Python Playwright with its Chromium
   ([tests/requirements-browser.txt](../../tests/requirements-browser.txt)).
3. Look at the new pictures, light and dark, before committing them.
