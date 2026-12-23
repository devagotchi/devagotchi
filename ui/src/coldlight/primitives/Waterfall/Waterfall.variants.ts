import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Waterfall",
  level: "primitive",
  summary:
    "One piece of work and every step inside it on one time line: each step a row with its name, a bar where and for how long it ran, and its time in words, steps nested under the step they ran in.",
  use: "A trace: a request and its tool call, queries, outside calls and a machine's hops; a call's hops; a build's stages. Times come from the API in milliseconds from the start; the frame draws the scale.",
  avoid: "Amounts side by side: use BarChart. A series over time: use LineChart. Events in order with no durations: use Timeline.",
  variants: {
    kind: {
      description: "What a step is, which gives its bar its colour (and its words say it too).",
      default: "span",
      values: {
        request: "The whole piece of work: the first row, the full width of what it took.",
        tool: "An AI tool call inside it.",
        query: "A statement the store ran.",
        outside: "A call to another service.",
        hop: "A hop to another process, timed there as a whole: drawn hatched, centred in the step around it, since where it starts is not recorded.",
        span: "Any other step.",
      },
    },
    density: {
      description: "How tall each row stands.",
      default: "comfortable",
      values: {
        comfortable: "A trace read on its own page.",
        compact: "A few hops under a table row or in a card.",
      },
    },
  },
  props: [
    { name: "label", type: "string", required: true, description: "What the work is (Request r-9f2…), naming the table to screen readers." },
    {
      name: "steps",
      type: "Array<{ id: string; name: string; start: number; duration: number; depth: number; kind?: WaterfallKind; detail?: string; whole?: boolean }>",
      required: true,
      description: "Each step, in the order they started: its name, when it started and how long it ran (milliseconds from the start of the work), how deep it is nested (0 is the work itself), its kind, a line of detail under its name, and whether it was timed as a whole.",
    },
    { name: "total", type: "number", description: "How long the work took, in milliseconds: the scale's end. The longest step's end unless given." },
    { name: "words", type: "{ step: string; start: string; took: string; whole: string; empty?: string; kinds: Record<WaterfallKind, string> }", required: true, description: "Its words: the columns' names, what a hatched bar means, what it says with no steps, and each kind's name." },
    { name: "formatTime", type: "(ms: number) => string", description: "A time in words (12.3 ms, 1.2 s); milliseconds to a tenth under a second, seconds above, unless given." },
    { name: "density", type: "'comfortable' | 'compact'", description: "See the density variants." },
  ],
  a11y: "A native table named by its label: each step a row whose header is its name (indented by its depth, and its kind in words), then when it started and how long it ran in words. The bars and the scale are pictures hidden from screen readers, so nothing rests on colour, place or length; a hatched bar's meaning is in words under the table. Colours are chart roles only; nothing moves under reduced motion.",
  example:
    '<Waterfall label="Request r-9f2" total={42} words={t.waterfall} steps={[{ id: "0", name: "POST /mcp", start: 0, duration: 42, depth: 0, kind: "request" }, { id: "1", name: "run", start: 2, duration: 38, depth: 1, kind: "tool" }]} />',
} as const satisfies ComponentMeta;

export type WaterfallKind = keyof typeof meta.variants.kind.values;
export type WaterfallDensity = keyof typeof meta.variants.density.values;

export interface WaterfallStep {
  id: string;
  name: string;
  /** Milliseconds from the start of the work. */
  start: number;
  /** Milliseconds it ran. */
  duration: number;
  /** How deep it is nested: 0 is the work itself. */
  depth: number;
  kind?: WaterfallKind;
  /** A line under its name (its table, its host, its outcome). */
  detail?: string;
  /** Timed as a whole by the process it ran in: where it starts is not recorded. */
  whole?: boolean;
}

export interface WaterfallWords {
  step: string;
  start: string;
  took: string;
  /** What a hatched bar means. */
  whole: string;
  empty?: string;
  kinds: Record<WaterfallKind, string>;
}

/** A time in words: `0.4 ms`, `12.3 ms`, `1.24 s`. */
export function formatMs(ms: number): string {
  if (ms >= 1000) return `${(ms / 1000).toLocaleString("en", { maximumFractionDigits: 2 })} s`;
  return `${ms.toLocaleString("en", { minimumFractionDigits: 1, maximumFractionDigits: 1 })} ms`;
}

/** Where a step's bar stands on the scale, as shares of `total` (0 to 1), never off its ends and
 *  never too thin to see. */
export function place(step: Pick<WaterfallStep, "start" | "duration">, total: number): { left: number; width: number } {
  if (total <= 0) return { left: 0, width: 1 };
  const left = Math.min(Math.max(step.start / total, 0), 1);
  const width = Math.min(Math.max(step.duration / total, 0.004), 1 - left);
  return { left, width: Math.max(width, 0.004) };
}

/** The scale's marks: the start, quarters and the end, each with its time. */
export function marks(total: number): number[] {
  return [0, 0.25, 0.5, 0.75, 1].map((share) => share * Math.max(total, 0));
}
