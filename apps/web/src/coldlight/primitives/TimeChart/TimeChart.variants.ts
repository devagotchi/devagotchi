import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "TimeChart",
  level: "primitive",
  summary:
    "The frame every chart over time stands in, on LayerChart: its name, a legend that hides and shows each series, the time axis and the value axis, a plot a pointer or a keyboard steps through with a tooltip, the same numbers as a table, and its loading and empty states. What is drawn in it is given as marks.",
  use: "Through LineChart and AreaChart, which draw lines and areas in it. Reach for it itself only to make another chart over time (bars per day, a band around a line): give it marks, a snippet of LayerChart's marks, and everything else comes with it.",
  avoid: "Any chart that LineChart or AreaChart already is. A few amounts side by side: use BarChart. Parts of one whole: use Donut. A small trend beside a figure: use Sparkline or StatTile.",
  variants: {
    size: {
      description: "How tall its plot is.",
      default: "standard",
      values: {
        compact: "Short: several charts side by side, or one beside a figure.",
        standard: "The usual chart in a card.",
        tall: "The one chart a screen is about.",
      },
    },
    state: {
      description: "Whether there is a series to draw.",
      default: "ready",
      values: {
        ready: "The plot, its legend and its table.",
        loading: "Still being read: the plot's shape, quietly shimmering, and busy to screen readers.",
        empty: "No points yet (or none given): its message says what fills it, where the plot would be.",
      },
    },
  },
  props: [
    { name: "label", type: "string", required: true, description: "What the chart shows (Sign-ups per day); it names the chart, its plot and its table." },
    { name: "labelHidden", type: "boolean", description: "Hide the label from sight when a heading beside the chart already says it (a Card's title); screen readers still hear it." },
    { name: "series", type: "Array<{ key: string; label: string }>", required: true, description: "What is measured, in order: each takes the next chart colour (spring, mint, lime, coral), and from the fifth a dashed line." },
    { name: "points", type: "Array<{ at: Date; values: Record<string, number | null> }>", required: true, description: "One point per time, oldest first, from the API: each series' value at it, or null where it was not measured." },
    { name: "marks", type: "Snippet<[{ series: Array<{ key: string; label: string; index: number }> }]>", required: true, description: "What is drawn for the series shown: LayerChart's marks (Spline, Area, Points, …), each with its seriesKey and the frame's class for its look (cl-line, cl-area, cl-point; data-dash on a line from the fifth series). LineChart and AreaChart give their own." },
    { name: "words", type: "{ table: string; time: string; legend?: string; empty?: string; loading?: string }", required: true, description: "Its words: the line that opens its table (Show the numbers), the table's time column (Day), the legend's name, and what it says when empty or loading." },
    { name: "summary", type: "string", description: "What the chart says in one sentence (Sign-ups rose from 3 to 16 a day), shown under its label and read with the plot by screen readers. Give every chart one: it is the chart's text alternative beside its table (WCAG 1.1.1)." },
    { name: "formatTime", type: "(at: Date) => string", description: "A time in words, in the tooltip, the table and what is read out; the day and month in the person's language unless given." },
    { name: "formatTick", type: "(at: Date) => string", description: "A time on the axis, shorter if need be; formatTime unless given." },
    { name: "formatValue", type: "(value: number) => string", description: "A value in words (1,240; $4,210; 3.2 s); the number in the person's language unless given." },
    { name: "stack", type: "boolean", description: "Each series is drawn on top of the ones before it, so the top is their total (AreaChart's stack)." },
    { name: "state", type: "'ready' | 'loading' | 'empty'", description: "See the state variants; empty when there are no points." },
    { name: "size", type: "'compact' | 'standard' | 'tall'", description: "See the size variants." },
  ],
  a11y:
    "A figure named by its label, its summary a sentence under it. Its drawing is hidden from screen readers; the plot is one stop for the keyboard (a group named by the label and described by the summary), with the page's focus ring: the arrow keys step from point to point (the way time runs on the screen, so right to left too), Home and End go to the first and the last, Escape leaves, and each point is shown in the tooltip and read out politely (its time, then each series and its value). A pointer does the same. With several series the legend is a list of toggle buttons (aria-pressed) that hide and show each, never the last one shown. The same numbers are always one step away in a table (a Disclosure), so nothing rests on the lines' colours or shapes; the series also differ by dash from the fifth. Colours are chart roles only; nothing moves under reduced motion.",
  example:
    '<TimeChart label="Visitors per day" series={[{ key: "visitors", label: "Visitors" }]} {points} words={t.chart}>{#snippet marks({ series })}{#each series as s (s.key)}<Spline seriesKey={s.key} />{/each}{/snippet}</TimeChart>',
} as const satisfies ComponentMeta;

export type TimeChartSize = keyof typeof meta.variants.size.values;
export type TimeChartState = keyof typeof meta.variants.state.values;

export interface TimeSeries {
  key: string;
  label: string;
}

export interface TimePoint {
  at: Date;
  values: Record<string, number | null>;
}

/** A series the chart shows, with its place in the order (its colour). */
export interface ShownSeries extends TimeSeries {
  index: number;
}

export interface TimeChartWords {
  /** The line that opens the numbers as a table (Show the numbers). */
  table: string;
  /** The table's time column (Day, Week). */
  time: string;
  /** The legend's name (Series). */
  legend?: string;
  /** Shown where the plot would be when there are no points (No sign-ups yet). */
  empty?: string;
  /** Read while loading (Reading sign-ups). */
  loading?: string;
}

/** The chart colour a series takes from its place: the four chart roles in turn. */
export function seriesColour(index: number): string {
  return `var(--cl-color-chart-series-${(index % 4) + 1})`;
}

/** The room, in pixels, the plot leaves at its left and right, where the time axis's first and last
 *  labels reach. */
export const PLOT_SIDE = 24;

/** How a time label stands on its tick, across the screen: its left edge, its middle or its right
 *  edge on it. */
export type LabelSide = "left" | "centre" | "right";

/** A time label: where its tick is across the plot (0 at its left, `plotWidth` at its right) and how
 *  wide its words are in the font they are drawn in. */
export interface TimeLabel {
  x: number;
  width: number;
}

/** Centred under its tick while it fits inside the chart (the plot and its side room); a label that
 *  would reach past the chart's side, as one at an end can in a wide font, is flush with its tick
 *  and reaches inwards instead (Vega-Lite's labelFlush), however wide its font draws it. */
export function labelSide({ x, width }: TimeLabel, plotWidth: number): LabelSide {
  if (plotWidth <= 0) return "centre";
  if (x - width / 2 < -PLOT_SIDE) return "left";
  if (x + width / 2 > plotWidth + PLOT_SIDE) return "right";
  return "centre";
}

/** The `text-anchor` that stands a label on that side of its tick: right to left, SVG reads `start`
 *  and `end` from the right, so they swap. */
export function textAnchor(side: LabelSide, rtl: boolean): "start" | "middle" | "end" {
  if (side === "centre") return "middle";
  return (side === "left") !== rtl ? "start" : "end";
}

/** Which time labels are drawn, given in time order: each stood as `labelSide` says, a label that
 *  would come within `gap` pixels of one already kept is left out, the first and the last kept
 *  first, then the newest back, so the labels never touch, whatever the font. */
export function keptLabels(labels: readonly TimeLabel[], plotWidth: number, gap = 4): boolean[] {
  const spans = labels.map((label) => {
    const side = labelSide(label, plotWidth);
    const left = side === "left" ? label.x : side === "right" ? label.x - label.width : label.x - label.width / 2;
    return { left, right: left + label.width };
  });
  const last = labels.length - 1;
  const rank = (index: number) => (index === last ? labels.length + 1 : index === 0 ? labels.length : index);
  const order = labels.map((_, index) => index).sort((a, b) => rank(b) - rank(a));
  const kept = labels.map(() => false);
  const taken: Array<{ left: number; right: number }> = [];
  for (const index of order) {
    const span = spans[index];
    if (!span || taken.some((other) => span.left < other.right + gap && span.right > other.left - gap)) continue;
    kept[index] = true;
    taken.push(span);
  }
  return kept;
}

/** The point a key moves to from `at` (-1 for none), the way time runs on the screen: right is later
 *  left to right and earlier right to left. Undefined for a key that does not move it. */
export function stepTo(key: string, at: number, count: number, reversed: boolean): number | undefined {
  if (count === 0) return undefined;
  const later = reversed ? "ArrowLeft" : "ArrowRight";
  const earlier = reversed ? "ArrowRight" : "ArrowLeft";
  if (key === "Home") return 0;
  if (key === "End") return count - 1;
  if (key === later) return at < 0 ? 0 : Math.min(count - 1, at + 1);
  if (key === earlier) return at < 0 ? count - 1 : Math.max(0, at - 1);
  return undefined;
}
