import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Pulse",
  level: "primitive",
  summary: "A small dot that breathes, beside words that say what is live.",
  use: "A state that is happening now: a machine online, a hub listening, an operation running. The words say it; the dot shows it is live.",
  avoid: "A state that is over or settled (use Badge), or anything that needs the person to act (use Notice).",
  variants: {
    tone: {
      description: "What is live. The words say it too.",
      default: "live",
      values: {
        live: "Online and answering: the mint spark.",
        accent: "This screen's own live thing: the spring accent.",
        pending: "Waiting on someone: the lime glow.",
        danger: "Live but failing: the coral.",
      },
    },
  },
  props: [
    { name: "label", type: "string", required: true, description: "What is live, in a word or two (Online, Listening)." },
    { name: "tone", type: "'live' | 'accent' | 'pending' | 'danger'", description: "See the tone variants." },
  ],
  a11y: "The words carry the state; the dot is hidden from screen readers and never the only sign. Under reduced motion every duration is 0, so it is still.",
  example: '<Pulse label="Online" />',
} as const satisfies ComponentMeta;

export type PulseTone = keyof typeof meta.variants.tone.values;
