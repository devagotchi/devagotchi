import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Timeline",
  level: "primitive",
  summary: "Events in the order they happened, on a rail, each with a mark whose tone says how it went; the ones that went wrong stand out.",
  use: "A history a person reads down: each update and rollback of a server, each run of a job, each change to one thing. The API gives the events in order (usually newest first) and each one's tone; give it an empty snippet that says what would be here (U7).",
  avoid: "Rows compared column by column: use Table. Things with no order in time: use List. One event that needs an answer: use Notice.",
  variants: {
    tone: {
      description: "How one event went, set per event by the tone function. Its words say it too; colour is never the only sign.",
      default: "neutral",
      values: {
        neutral: "A plain event: nothing changed, or a fact. A hollow mark.",
        success: "It worked: deployed, done.",
        pending: "Waiting or held. A hollow mark in the pending colour.",
        warning: "Needs attention though it recovered, such as a rollback: the event's line is tinted.",
        danger: "Failed: the event's line is tinted so it stands out.",
      },
    },
  },
  props: [
    { name: "items", type: "T[]", required: true, description: "The events, in the order the API gave them." },
    { name: "item", type: "Snippet<[T]>", required: true, description: "How one event is drawn: what happened, when, and why." },
    { name: "key", type: "(item: T) => string", required: true, description: "Each event's stable identity, so lines keep their place when the list changes." },
    { name: "label", type: "string", required: true, description: "What the timeline is (Update history), read out as the list's name." },
    { name: "tone", type: "(item: T) => 'neutral' | 'success' | 'pending' | 'warning' | 'danger'", description: "How each event went; neutral unless given. See the tone variants." },
    { name: "empty", type: "Snippet", description: "Shown in place of the timeline when there are no events: what would be here." },
  ],
  a11y: "A native <ol> named by aria-label, so a screen reader says what the timeline is and how many events it holds, in order. The rail and the marks are drawn by CSS and hidden from screen readers; each event's own words say what happened, so nothing depends on the mark's colour or shape. When empty, the empty snippet is shown instead and no empty list is announced.",
  example: '<Timeline items={history} key={(e) => String(e.at)} label="Update history" tone={(e) => (e.failed ? "danger" : "success")}>{#snippet item(e)}{e.what}{/snippet}</Timeline>',
} as const satisfies ComponentMeta;

export type TimelineTone = keyof typeof meta.variants.tone.values;
