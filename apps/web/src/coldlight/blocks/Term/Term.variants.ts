import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Term",
  level: "block",
  summary: "A word a person may not know, marked in the text, that explains itself in one sentence on hover, focus or tap.",
  use: "A word of the trade on a screen (broker, lease, handoff, permission) whose one-sentence meaning comes from the hub's knowledge (`kind: term`). The word stays readable in the sentence; the meaning is one press away.",
  avoid:
    "More than one sentence, or anything with a link: use KnowledgeDrop. A word the screen's own text already explains. Every word on a screen: mark the few a newcomer would trip on.",
  variants: {},
  props: [
    { name: "word", type: "string", required: true, description: "The word as it reads in the sentence." },
    { name: "text", type: "string", required: true, description: "Its meaning: one plain sentence, from the hub's knowledge." },
    { name: "placement", type: "'above' | 'below'", description: "Which side the meaning appears on (Tooltip's placement)." },
  ],
  a11y:
    "The word is a button in the text, so keyboard and touch reach it; its meaning is its description (aria-describedby), read by a screen reader with the word whether or not it is showing. It shows on hover, focus and tap, and Escape hides it (Tooltip).",
  example: '<p>Its <Term word="broker" text={knowledge.text("machines.broker.term")} /> runs what your AI asks.</p>',
} as const satisfies ComponentMeta;
