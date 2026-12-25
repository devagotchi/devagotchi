import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "AreaChart",
  level: "primitive",
  summary:
    "One or several series over time as filled areas, overlapping or stacked so their top is the total, on LayerChart: a time axis, a value axis from 0, a legend, a tooltip a pointer or the keyboard moves, and the same numbers as a table.",
  use: "How much over time, when the amount under the line matters: sign-ups per day stacked by where they came from (the top is every sign-up), revenue by plan by month, calls by AI app. Overlapping, two or three measures on one scale.",
  avoid: "The exact path of several measures that cross: use LineChart. Parts of one whole at one time: use Donut. A small trend beside a figure: use Sparkline or StatTile.",
  variants: {
    layout: {
      description: "How several areas share the plot.",
      default: "overlap",
      values: {
        overlap: "Each from 0, lightly filled so the ones behind show through: measures compared on one scale.",
        stack: "Each on top of the ones before it, more fully filled, so the top is their total: parts of a whole over time (sign-ups by where they came from).",
      },
    },
    size: {
      description: "How tall its plot is (TimeChart's sizes).",
      default: "standard",
      values: {
        compact: "Short: several charts side by side, or one beside a figure.",
        standard: "The usual chart in a card.",
        tall: "The one chart a screen is about.",
      },
    },
  },
  props: [
    { name: "label", type: "string", required: true, description: "What the chart shows (Sign-ups per day, by where they came from); it names the chart, its plot and its table." },
    { name: "labelHidden", type: "boolean", description: "Hide the label from sight when a heading beside it already says it; screen readers still hear it." },
    { name: "series", type: "Array<{ key: string; label: string }>", required: true, description: "The areas, in order (the first at the foot when stacked): each takes the next chart colour, its line dashed from the fifth." },
    { name: "points", type: "Array<{ at: Date; values: Record<string, number | null> }>", required: true, description: "One point per time, oldest first: each series' value there (its own value, not the total so far, when stacked)." },
    { name: "words", type: "{ table: string; time: string; legend?: string; empty?: string; loading?: string }", required: true, description: "Its words, from the screen's content.ts (TimeChart's words)." },
    { name: "summary", type: "string", description: "What the chart says in one sentence, shown under its label and read with the plot by screen readers: its text alternative beside its table. Give every chart one." },
    { name: "formatTime", type: "(at: Date) => string", description: "A time in words; the day and month in the person's language unless given." },
    { name: "formatTick", type: "(at: Date) => string", description: "A time on the axis; formatTime unless given." },
    { name: "formatValue", type: "(value: number) => string", description: "A value in words; the number in the person's language unless given." },
    { name: "state", type: "'ready' | 'loading' | 'empty'", description: "TimeChart's states: loading keeps the plot's shape, empty says what fills it." },
    { name: "layout", type: "'overlap' | 'stack'", description: "See the layout variants." },
    { name: "size", type: "'compact' | 'standard' | 'tall'", description: "See the size variants." },
  ],
  a11y:
    "TimeChart's: a figure named by its label, a plot that is one keyboard stop where the arrow keys, Home and End step through the points (each shown in the tooltip and read out, each series by its own value, stacked or not), a legend of toggle buttons, and the numbers always one step away as a table. Areas differ by colour and order, their lines from the fifth by dash; nothing rests on colour alone.",
  example:
    '<AreaChart label={t.sources.title} labelHidden layout="stack" series={t.sources.series} points={signUpsBySource} words={t.chart} />',
} as const satisfies ComponentMeta;

export type AreaChartLayout = keyof typeof meta.variants.layout.values;
export type AreaChartSize = keyof typeof meta.variants.size.values;
