import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Meter",
  level: "primitive",
  summary: "How much of a known whole one measured value is: a share of tokens, of a budget, of a quota.",
  use: "Beside a number the API measured, when its size against a whole the API also gave tells more than the number alone: one tool's share of the tokens spent, a list's size against its budget.",
  avoid: "Progress of something still running: say what is happening in words, or use Button's busy state. A value with no whole to compare it to: write the number.",
  variants: {
    tone: {
      description: "What the share means. The words say it too; colour is never the only sign.",
      default: "accent",
      values: {
        accent: "The measure the screen is about: a share of what was spent.",
        neutral: "A plain measure beside others, with no judgement.",
        warning: "Past a limit the API named: a budget used up, a size an AI client warns about.",
      },
    },
  },
  props: [
    { name: "label", type: "string", required: true, description: "What is measured, as a noun (read_file, Text tokens)." },
    { name: "value", type: "number", required: true, description: "The measured value, from the API." },
    { name: "max", type: "number", required: true, description: "The whole it is a share of, from the API. A whole of 0 shows an empty meter." },
    { name: "valueText", type: "string", required: true, description: "The value in words, shown beside the label and read out (3,000 tokens, 64%)." },
    { name: "tone", type: "'accent' | 'neutral' | 'warning'", description: "See the tone variants." },
  ],
  a11y: "role=meter on the bar, named by the label, with aria-valuemin, aria-valuemax, aria-valuenow and aria-valuetext, so a screen reader reads the words shown, not a bare number. The label and the value text are visible, so the meter never depends on its colour or its length alone. It takes no focus.",
  example: '<Meter label="read_file" value={3000} max={4070} valueText="3,000 tokens" />',
} as const satisfies ComponentMeta;

export type MeterTone = keyof typeof meta.variants.tone.values;
