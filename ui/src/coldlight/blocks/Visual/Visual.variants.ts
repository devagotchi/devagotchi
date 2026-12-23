import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Visual",
  level: "block",
  summary: "One of ColdLight's flat vector 2.0 illustrations, drawn in the theme's colours with a spark of life (references.md).",
  use: "Beside a heading, in an empty state or a guide, to show at a glance what a screen or step is about: the hub, a machine, an AI app, the phone, a connection, or nothing yet.",
  avoid: "Saying something only the picture says: the words must say it too. Status (use Badge or Pulse).",
  variants: {
    kind: {
      description: "What it shows.",
      default: "hub",
      values: {
        hub: "The service itself: the hub everything connects to.",
        machine: "A person's computer or server.",
        ai: "An AI app: Claude, ChatGPT, Grok, Codex.",
        phone: "The installed app on a phone, with a notification.",
        person: "The person: you, the customer, the operator.",
        connect: "Two things joined: a connection being made.",
        empty: "Nothing here yet: an open box.",
      },
    },
    size: {
      description: "How large it is drawn.",
      default: "medium",
      values: {
        small: "Beside a line of text or in a list.",
        medium: "Beside a card's heading or in an empty state.",
        large: "The one picture of a screen: a welcome, a guide.",
      },
    },
  },
  props: [
    { name: "kind", type: "'hub' | 'machine' | 'ai' | 'phone' | 'person' | 'connect' | 'empty'", required: true, description: "See the kind variants." },
    { name: "size", type: "'small' | 'medium' | 'large'", description: "See the size variants." },
    { name: "label", type: "string", description: "What it shows, when that adds to the words around it; without it, it is decoration and hidden from screen readers." },
  ],
  a11y: "Decoration by default (aria-hidden); with a label it is an image named by it. Its twinkle is opacity only, and still under reduced motion.",
  example: '<Visual kind="machine" />',
} as const satisfies ComponentMeta;

export type VisualKind = keyof typeof meta.variants.kind.values;
export type VisualSize = keyof typeof meta.variants.size.values;
