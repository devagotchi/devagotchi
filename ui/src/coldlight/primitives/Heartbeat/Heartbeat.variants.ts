import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Heartbeat",
  level: "primitive",
  summary: "Who holds a piece of work and whether they are still heard from: a mark that beats while they answer, their name, and how long ago they last did.",
  use: "Beside a ticket, a job or a session that an agent or a person holds, as the hub reports it: whether its lease still holds and when the holder was last heard from. The words say it; the mark shows it at a glance.",
  avoid: "A machine or a service being online (use Pulse). A state with nobody holding it (use Badge). Anything the person must act on (use Notice).",
  variants: {
    state: {
      description: "How the hub last heard from the holder. The words say it too; the mark is never the only sign.",
      default: "live",
      values: {
        live: "Answering: its lease holds. A filled mint mark with a ring that beats out from it.",
        silent: "Holding it, not heard from yet: a still, hollow mark.",
        lapsed: "Stopped answering: its lease lapsed and the work goes back to be picked up. A still coral mark, and the words in coral.",
      },
    },
  },
  props: [
    { name: "who", type: "string", required: true, description: "Who holds it, as the hub names them (claude, codex, a person)." },
    { name: "detail", type: "string", description: "When it was last heard from, in words (last heartbeat 12 s ago, stopped answering 3 min ago)." },
    { name: "datetime", type: "string", description: "That moment as an ISO 8601 time: the detail becomes a <time> carrying it." },
    { name: "state", type: "'live' | 'silent' | 'lapsed'", description: "See the state variants." },
  ],
  a11y: "Plain inline text, read in its place: the name, then the detail. The mark is hidden from screen readers, so the words carry the state; a lapsed holder's words also change colour, never colour alone. It takes no focus. Under reduced motion every duration is 0, so the ring does not beat.",
  example: '<Heartbeat who="claude" detail="last heartbeat 12 s ago" />',
} as const satisfies ComponentMeta;

export type HeartbeatState = keyof typeof meta.variants.state.values;
