import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "StatTile",
  level: "primitive",
  summary: "One figure a dashboard is watched for: its label, the figure, how it changed against the period before, its shape over time, and the way to the rows behind it.",
  use: "A dashboard's headline numbers, from the API: sign-ups this week, customers on a paid plan, revenue this month, calls today, failures. Every figure links to the rows behind it (ui.md U21), so give it href and linkLabel. Several stand side by side in a grid of their own.",
  avoid:
    "A figure inside a sentence: use CountUp inline. A share of a whole: use Meter. A series whose exact values matter: use LineChart or a Table. A state in a word (online, waiting): use Badge.",
  variants: {
    size: {
      description: "How large the figure stands.",
      default: "standard",
      values: {
        compact: "A row of many small figures: a customer's usage in their detail, a strip under a chart.",
        standard: "The usual dashboard figure, four or so to a row.",
        hero: "The one figure a screen is about: larger, with its sparkline beside it on a wide tile.",
      },
    },
    state: {
      description: "Whether there is a figure to show.",
      default: "ready",
      values: {
        ready: "The figure, its change and its sparkline.",
        loading: "Still being read: the tile's own shape, quietly shimmering, so nothing moves when the figure arrives (ui.md U22 Q3).",
        empty: "Nothing to count yet: the message says what fills it (No sign-ups yet).",
        error: "It could not be read: the message says what happened, and the action offers to try again.",
      },
    },
    reading: {
      description: "How its change reads, from the change's direction and upIs: it is not chosen. Its words say it too; colour is never the only sign.",
      default: "neutral",
      values: {
        good: "Moved the way that is wanted (sign-ups up, failures down): in the success colour.",
        bad: "Moved the way that is not wanted (failures up, revenue down): in the danger colour.",
        neutral: "Flat, or a measure that is neither good nor bad when it moves: in the plain text colour.",
      },
    },
  },
  props: [
    { name: "label", type: "string", required: true, description: "What the figure is, as a noun (Sign-ups this week); it names the tile to screen readers." },
    { name: "value", type: "string | number", description: "The figure. A number counts up to it as it appears (a count); a string is shown as written (money, a share, a time), formatted by the caller." },
    { name: "change", type: "{ direction: 'up' | 'down' | 'flat'; text: string }", description: "How it moved against the period before, from the API: the direction draws the arrow and its colour, the text says it in full words (Up 12% on the 7 days before)." },
    { name: "upIs", type: "'good' | 'bad' | 'neutral'", description: "Whether up is the way that is wanted (sign-ups) or not (failures, costs), or neither. Good unless given." },
    { name: "spark", type: "{ values: number[]; label: string; valueText: string; tone?: SparklineTone }", description: "Its shape over time, oldest first: drawn as a Sparkline whose words name it to screen readers." },
    { name: "href", type: "string", description: "Where the rows behind the figure are; the whole tile then opens it." },
    { name: "linkLabel", type: "string", description: "The link's words, saying where it goes (See every sign-up); needed with href." },
    { name: "state", type: "'ready' | 'loading' | 'empty' | 'error'", description: "See the state variants." },
    { name: "message", type: "string", description: "What the tile says in place of its figure while loading (read to screen readers), when empty or when it failed." },
    { name: "action", type: "Snippet", description: "A control under the figure or message, such as a Button to try again after an error." },
    { name: "size", type: "'compact' | 'standard' | 'hero'", description: "See the size variants." },
  ],
  a11y: "A group named by its label (role=group, aria-labelledby), read in order: the label, the figure, the change in words, the link. The change's arrow and the sparkline's drawing are pictures; the words carry the meaning, so nothing rests on colour or shape. With href, the link covers the whole tile, so the tile is one target, at least 48 dp, with the page's focus ring around the tile; an action stays its own target above it. While loading the group is aria-busy and its message is read in place of the figure; the shimmer is still under reduced motion. The arrows turn with the writing direction.",
  example:
    '<StatTile label="Sign-ups this week" value={42} change={{ direction: "up", text: "Up 12% on the week before" }} spark={{ values: daily, label: "Sign-ups per day", valueText: "9 today" }} href="/customers" linkLabel="See every sign-up" />',
} as const satisfies ComponentMeta;

export type StatTileSize = keyof typeof meta.variants.size.values;
export type StatTileState = keyof typeof meta.variants.state.values;
export type StatTileReading = keyof typeof meta.variants.reading.values;
export type StatTileUpIs = "good" | "bad" | "neutral";
export type StatTileDirection = "up" | "down" | "flat";

export interface StatTileChange {
  direction: StatTileDirection;
  text: string;
}

/** How a change reads: up is good, bad or neither, and down is the other way. */
export function readingOf(direction: StatTileDirection | undefined, upIs: StatTileUpIs): StatTileReading {
  if (!direction || direction === "flat" || upIs === "neutral") return "neutral";
  return (direction === "up") === (upIs === "good") ? "good" : "bad";
}
