import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "DidYouKnow",
  level: "block",
  summary: "A factoid about how software is made, with its source, and a button for the next one.",
  use: "A moment the person waits (a machine joining, a build running) or a quiet corner of a screen: the hub's knowledge entries of `kind: did_you_know` for that screen's domain. Every fact cites where it comes from.",
  avoid:
    "Anything the person needs to do the task in front of them: put it on the page or in a KnowledgeDrop. A fact without a source: the hub refuses those.",
  variants: {},
  props: [
    { name: "heading", type: "string", required: true, description: "The card's heading (\"Did you know?\")." },
    { name: "facts", type: "{ text: string; source: string | null }[]", required: true, description: "The facts, in the order to show them. Nothing renders when there are none." },
    { name: "start", type: "number", description: "Which fact to show first, so a screen can vary it (wraps around)." },
    { name: "sourceLabel", type: "string", required: true, description: "The words of the link to a fact's source." },
    { name: "nextLabel", type: "string", required: true, description: "The words of the button that shows the next fact." },
  ],
  a11y:
    "A Card with a real heading. The fact is a polite live region, so the next fact is read when the button shows it; the source link and then the button follow it in reading and Tab order, and the button is only there when there is more than one fact. The source link opens in a new tab.",
  example:
    '<DidYouKnow heading="Did you know?" facts={knowledge.facts("machines")} sourceLabel="Source" nextLabel="Another" />',
} as const satisfies ComponentMeta;
