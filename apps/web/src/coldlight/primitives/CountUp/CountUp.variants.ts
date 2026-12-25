import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "CountUp",
  level: "primitive",
  summary: "A number that counts up to its value when it appears, and to each new value after.",
  use: "A headline figure the API gave (calls today, customers, machines online), where seeing it rise tells the person it is live.",
  avoid: "Money, a version or an id: numbers that must never be shown in between. Text that is not a count.",
  variants: {
    size: {
      description: "How large the number stands.",
      default: "figure",
      values: {
        inline: "In a sentence, as large as the text around it.",
        figure: "A stat tile's number.",
        hero: "The one figure a screen is about.",
      },
    },
  },
  props: [
    { name: "value", type: "number", required: true, description: "The count, from the API. A new value counts on from the shown one." },
    { name: "suffix", type: "string", description: "Words or a sign after the number (%, calls)." },
    { name: "size", type: "'inline' | 'figure' | 'hero'", description: "See the size variants." },
  ],
  a11y: "Plain text: a screen reader reads the number when it reaches it, after the count (0.7s). Under reduced motion it shows the value at once.",
  example: "<CountUp value={1240} />",
} as const satisfies ComponentMeta;

export type CountUpSize = keyof typeof meta.variants.size.values;
