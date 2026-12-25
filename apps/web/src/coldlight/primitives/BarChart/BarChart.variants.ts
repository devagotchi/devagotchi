import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "BarChart",
  level: "primitive",
  summary: "A few named amounts side by side as bars that grow into place, with their words beside them.",
  use: "Comparing up to about ten amounts the API gave: calls by tool, customers by plan, machines by status.",
  avoid: "A single share of a whole (use Meter), a series over time (use Sparkline), parts of one whole (use Donut).",
  variants: {
    colour: {
      description: "How the bars are coloured.",
      default: "series",
      values: {
        series: "Each bar the next chart colour: spring, mint, lime, coral.",
        accent: "Every bar in the accent: one measure, ranked.",
      },
    },
  },
  props: [
    { name: "bars", type: "Array<{ label: string; value: number; valueText: string }>", required: true, description: "The amounts, in the order to show them, from the API." },
    { name: "label", type: "string", required: true, description: "What the chart compares (Calls by tool), read out as the list's name." },
    { name: "colour", type: "'series' | 'accent'", description: "See the colour variants." },
  ],
  a11y: "A list named by its label, each item its label and its value in words; the bar is hidden from screen readers, so the chart is read, not guessed from lengths.",
  example: '<BarChart label="Calls by tool" bars={[{ label: "read_file", value: 640, valueText: "640 calls" }]} />',
} as const satisfies ComponentMeta;

export type BarChartColour = keyof typeof meta.variants.colour.values;
