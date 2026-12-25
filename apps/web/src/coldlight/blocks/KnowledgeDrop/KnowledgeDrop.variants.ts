import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "KnowledgeDrop",
  level: "block",
  summary: "A short explainer of how development is done, opened beside the thing it is about, with where to read more.",
  use: "Beside a control or a step whose why matters (one owner at a time, why one line joins a machine, why a key never reaches the AI): the hub's knowledge entry of `kind: drop`, a heading, a short paragraph and up to four links.",
  avoid:
    "One sentence about a word: use Term. Something every person must read to go on: put it on the page. A fact for the waiting moments: use DidYouKnow.",
  variants: {},
  props: [
    { name: "title", type: "string", required: true, description: "The drop's heading: also the button's words unless `label` is given." },
    { name: "text", type: "string", required: true, description: "The explanation: a short paragraph." },
    { name: "refs", type: "{ label: string; href: string }[]", description: "Where to read more." },
    { name: "label", type: "string", description: "The button's words, when they should differ from the title (\"Why?\")." },
    { name: "closeLabel", type: "string", required: true, description: "The close button's name for a screen reader." },
    { name: "align", type: "'start' | 'end'", description: "Which edge the panel lines up with (Popover's align)." },
  ],
  a11y:
    "A Popover: a button that says whether it is open, a panel named by the drop's title that takes focus when it opens, Escape and the close button put focus back. Links open in a new tab and say so to a screen reader through their text.",
  example:
    '<KnowledgeDrop title={drop.title} text={drop.text} refs={drop.refs} closeLabel="Close" />',
} as const satisfies ComponentMeta;
