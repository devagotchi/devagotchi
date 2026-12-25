import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Donut",
  level: "primitive",
  summary: "The parts of one whole as a ring, its total in the middle and every part named in the legend.",
  use: "Two to six parts that add up to something the API counted: customers by plan, machines by status.",
  avoid: "Amounts that do not add up to one whole (use BarChart), or more than six parts (use a table).",
  variants: {
    size: {
      description: "How large the ring is.",
      default: "small",
      values: {
        small: "In a card beside other figures.",
        large: "The one chart a card is about.",
      },
    },
  },
  props: [
    { name: "parts", type: "Array<{ label: string; value: number; valueText: string }>", required: true, description: "The parts, in the order to show them, from the API." },
    { name: "label", type: "string", required: true, description: "What the whole is (Customers by plan)." },
    { name: "total", type: "string", required: true, description: "The whole, as the middle shows it (12)." },
    { name: "size", type: "'small' | 'large'", description: "See the size variants." },
  ],
  a11y: "The ring is one image named by its label and total; every part is in the legend in words, so no colour has to be told apart.",
  example: '<Donut label="Customers by plan" total="12" parts={[{ label: "Free", value: 9, valueText: "9" }]} />',
} as const satisfies ComponentMeta;

export type DonutSize = keyof typeof meta.variants.size.values;
