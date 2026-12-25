import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Sparkline",
  level: "primitive",
  summary: "The shape of a series over time, in a small line and its area, with words for what it is and where it ended.",
  use: "Beside a figure, to show how it got there: calls per hour today, sign-ups per day this month. The API gives the values in order.",
  avoid: "A series whose exact values matter (use a table), or one with fewer than three points (write the numbers).",
  variants: {
    tone: {
      description: "The series' colour, from the chart series. The words say what it is too.",
      default: "accent",
      values: {
        accent: "The measure the screen is about (spring).",
        live: "Something live or growing well (mint).",
        pending: "Something waiting or new (lime).",
        danger: "Failures or refusals (coral).",
      },
    },
    caption: {
      description: "Whether its words show under the line. They always name the drawing to screen readers.",
      default: "shown",
      values: {
        shown: "The label and where it ended, under the line: a sparkline on its own.",
        hidden: "The line alone, where the figure and label beside it already say it (a StatTile).",
      },
    },
  },
  props: [
    { name: "values", type: "number[]", required: true, description: "The series, oldest first, from the API." },
    { name: "label", type: "string", required: true, description: "What the series is (Calls per hour)." },
    { name: "valueText", type: "string", required: true, description: "Where it ended, in words (42 in the last hour)." },
    { name: "tone", type: "'accent' | 'live' | 'pending' | 'danger'", description: "See the tone variants." },
    { name: "caption", type: "'shown' | 'hidden'", description: "See the caption variants." },
  ],
  a11y: "The drawing is one image named by its label and value text; the same words are visible under it (or, with caption hidden, in the figure beside it), so nothing depends on the line's shape or colour.",
  example: '<Sparkline values={[3, 5, 4, 9, 12]} label="Calls per hour" valueText="12 in the last hour" />',
} as const satisfies ComponentMeta;

export type SparklineTone = keyof typeof meta.variants.tone.values;
export type SparklineCaption = keyof typeof meta.variants.caption.values;
