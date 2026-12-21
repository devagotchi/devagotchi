import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Disclosure",
  level: "primitive",
  summary: "A line that opens to show more beneath it, and closes again: detail kept one step away.",
  use: "Technical or long detail a person may want but does not need to finish the task (ui.md U14): a ticket's full history, the raw answer behind a summary, advanced settings. The line says what is inside and how much.",
  avoid: "Content every person must read: put it on the page. Switching between views of the same thing: use Tabs. A few lines beside a control: use Popover or Tooltip.",
  variants: {
    surface: {
      description: "What it sits on.",
      default: "plain",
      values: {
        plain: "No edge of its own: inside a card or a panel.",
        edged: "Its own hairline edge and surface: straight on the page.",
      },
    },
  },
  props: [
    { name: "label", type: "string", required: true, description: "What opening it shows (What happened), as the line's words." },
    { name: "detail", type: "string", description: "How much is inside, after the label (24 events)." },
    { name: "open", type: "boolean", description: "Whether it is open. Bindable; closed unless given." },
    { name: "children", type: "Snippet", required: true, description: "What it shows when open." },
    { name: "surface", type: "'plain' | 'edged'", description: "See the surface variants." },
  ],
  a11y: "A native <details> and <summary>: the line is a button that a keyboard reaches with Tab and opens with Enter or Space, and a screen reader says whether it is open. The line is at least 48 dp tall. The chevron is hidden from screen readers and turns from right to down as it opens; nothing moves under reduced motion.",
  example: '<Disclosure label="What happened" detail="24 events">…</Disclosure>',
} as const satisfies ComponentMeta;

export type DisclosureSurface = keyof typeof meta.variants.surface.values;
