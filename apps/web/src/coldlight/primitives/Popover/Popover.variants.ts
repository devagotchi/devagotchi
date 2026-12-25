import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Popover",
  level: "primitive",
  summary: "A small panel a button opens beside itself, for a few lines a person asks to see.",
  use: "Guidance a person opens when they want it, next to what it explains: what an app can never do, what a term means in full, the details behind a number. It may hold a list, a link or a button.",
  avoid:
    "A question that must be answered before going on, or a form: use Dialog. One sentence about a control: use Tooltip. Anything every person needs to read: put it on the page.",
  variants: {
    align: {
      description: "Which edge of the button the panel lines up with.",
      default: "start",
      values: {
        start: "Its start edge: the usual, for a button at the start of a line.",
        end: "Its end edge: for a button at the end of a line, so the panel stays on the screen.",
      },
    },
    side: {
      description: "Which side of the button the panel opens on, so it stays on the screen.",
      default: "below",
      values: {
        below: "Under the button: the usual, for a button near the top of the screen.",
        above: "Over the button: for a button at the foot of the screen or of a side menu.",
      },
    },
  },
  props: [
    { name: "label", type: "string", required: true, description: "The button's words: what opening it shows (What it can never do)." },
    { name: "title", type: "string", required: true, description: "The panel's heading, and its accessible name." },
    { name: "closeLabel", type: "string", required: true, description: "The accessible name of the panel's close button (Close)." },
    { name: "children", type: "Snippet", required: true, description: "The panel's content." },
    { name: "trigger", type: "Snippet", description: "What the button shows in place of its words (an avatar); the words become its accessible name." },
    { name: "open", type: "boolean", description: "Whether the panel is showing. Bindable." },
    { name: "align", type: "'start' | 'end'", description: "See the align variants." },
    { name: "side", type: "'below' | 'above'", description: "See the side variants." },
  ],
  a11y:
    "The button says whether the panel is open (aria-expanded) and which panel it opens (aria-controls). Opening moves focus into the panel, a non-modal dialog named by its title; Escape and the close button close it and put focus back on the button. A press outside it closes it, and so does moving focus out of it. The button and the close button are at least 48 dp.",
  example:
    '<Popover label={t.neverLabel} title={t.neverTitle} closeLabel={t.close}><ul>{#each answer.never as line (line)}<li>{line}</li>{/each}</ul></Popover>',
} as const satisfies ComponentMeta;

export type PopoverAlign = keyof typeof meta.variants.align.values;
export type PopoverSide = keyof typeof meta.variants.side.values;
