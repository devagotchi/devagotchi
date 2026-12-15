# The look, for review (components plan C0)

These are the screens the UI is being built towards, drawn before they are built so the
operator can approve the look first ([components.md](../../.ai/dev/plans/components.md) C0,
rules U14 to U19 in [ui.md](../../.ai/patterns/ui.md)). Every board is shown light and dark,
in the operator's palette, never white.

**In VS Code:** open this file and press `Ctrl+Shift+V` (Markdown preview), or click any
picture's file in `shots/` to open it in the image viewer. The same boards, animated and
commentable, are on the [design canvas](https://claude.ai/artifact/2U8CsyXCMiNHUnfLqcMNVG).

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

A passkey first, Google second, a password last, beside what the product does.

![Sign in, light](shots/sign-in-light.png)
![Sign in, dark](shots/sign-in-dark.png)

## In the chat: file, folder, terminal

What the AI app shows when it reads a file, lists a folder, or runs a long command.

![Chat cards, light](shots/chat-cards-light.png)
![Chat cards, dark](shots/chat-cards-dark.png)

## Components

Buttons and how they move, fields, status, tooltip, menu, elevation, a toast, and the type.

![Components, light](shots/components-light.png)
![Components, dark](shots/components-dark.png)

## Known faults

- Dark: the "End session" button is white text on light pink, below the contrast it needs.
- Sign in, the chat cards and the components are plainer than Landing and Home, and the chat
  cards board has an empty band at its foot.

## Changing a board

The boards in `canvas/` are the source; the canvas is published from them.

1. Edit `canvas/<Board>.dc.html` (`canvas.json` holds each board's size and place).
2. Render the pictures again, every board or one:

   ```sh
   python3 ui/design/render.py
   python3 ui/design/render.py Landing
   ```

   It needs Python Playwright with its Chromium
   ([tests/requirements-browser.txt](../../tests/requirements-browser.txt)).
3. Look at the new pictures, light and dark, before committing them.
