import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "LineChart",
  level: "primitive",
  summary: "One or several series over time as lines, on LayerChart: a time axis, a value axis from 0, a legend, a tooltip a pointer or the keyboard moves, and the same numbers as a table.",
  use: "How measures moved over days, weeks or months, when the exact path matters: sign-ups and visits per day, calls and failures per hour, revenue by month. Several lines compare measures on one scale. The API gives the points, oldest first.",
  avoid:
    "Parts that add up to a total over time (sign-ups by where they came from): use AreaChart with stack. A small trend beside a figure: use Sparkline or StatTile. A few amounts side by side: use BarChart.",
  variants: {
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
    { name: "label", type: "string", required: true, description: "What the chart shows (Sign-ups and visits per day); it names the chart, its plot and its table." },
    { name: "labelHidden", type: "boolean", description: "Hide the label from sight when a heading beside it already says it; screen readers still hear it." },
    { name: "series", type: "Array<{ key: string; label: string }>", required: true, description: "The lines, in order: each takes the next chart colour (spring, mint, lime, coral), dashed from the fifth." },
    { name: "points", type: "Array<{ at: Date; values: Record<string, number | null> }>", required: true, description: "One point per time, oldest first: each line's value there, or null where it was not measured (a gap)." },
    { name: "words", type: "{ table: string; time: string; legend?: string; empty?: string; loading?: string }", required: true, description: "Its words, from the screen's content.ts (TimeChart's words)." },
    { name: "summary", type: "string", description: "What the chart says in one sentence, shown under its label and read with the plot by screen readers: its text alternative beside its table. Give every chart one." },
    { name: "formatTime", type: "(at: Date) => string", description: "A time in words; the day and month in the person's language unless given." },
    { name: "formatTick", type: "(at: Date) => string", description: "A time on the axis; formatTime unless given." },
    { name: "formatValue", type: "(value: number) => string", description: "A value in words; the number in the person's language unless given." },
    { name: "state", type: "'ready' | 'loading' | 'empty'", description: "TimeChart's states: loading keeps the plot's shape, empty says what fills it." },
    { name: "size", type: "'compact' | 'standard' | 'tall'", description: "See the size variants." },
  ],
  a11y:
    "TimeChart's: a figure named by its label, a plot that is one keyboard stop where the arrow keys, Home and End step through the points (each shown in the tooltip and read out), a legend of toggle buttons, and the numbers always one step away as a table. Lines differ by colour and, from the fifth, by dash; nothing rests on colour alone.",
  example:
    '<LineChart label={t.daily.title} labelHidden series={[{ key: "visitors", label: t.visitors }, { key: "made", label: t.made }]} points={daily} words={t.chart} />',
} as const satisfies ComponentMeta;

export type LineChartSize = keyof typeof meta.variants.size.values;
