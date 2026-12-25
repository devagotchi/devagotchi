import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Reveal",
  level: "primitive",
  summary: "Content that rises into place the first time it scrolls into view, a step after the one before it.",
  use: "Around each card or section of a dashboard, with its place in the order as `step`, so a screen arrives in reading order instead of all at once.",
  avoid: "Anything the person is already looking at when it changes (use the component's own transition), and dialogs (they have their own).",
  variants: {
    from: {
      description: "Where it rises from.",
      default: "below",
      values: {
        below: "Up from a little below: the usual, for cards and sections.",
        left: "In from a little to the left: items of a list that reads across.",
        none: "Only fading in: something that must not move.",
      },
    },
  },
  props: [
    { name: "children", type: "Snippet", required: true, description: "What rises into place." },
    { name: "step", type: "number", description: "Its place in the order, from 0: each step waits a little more." },
    { name: "from", type: "'below' | 'left' | 'none'", description: "See the from variants." },
  ],
  a11y: "Only how it appears changes: the content is in the page, in order, from the start, for a screen reader and the keyboard. Under reduced motion it is simply there.",
  example: "<Reveal step={1}><Card title=\"Machines\">…</Card></Reveal>",
} as const satisfies ComponentMeta;

export type RevealFrom = keyof typeof meta.variants.from.values;
