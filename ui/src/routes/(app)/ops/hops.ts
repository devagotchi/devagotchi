// A call's hops as the ops screens show them (dev build and diagnostics, D4): each hop's
// time in milliseconds, from the microseconds the engine records (`devagotchi_contracts::Hop`).

import type { HopTime } from "../../../api/generated/ops.ts";

const decimal = new Intl.NumberFormat("en", { minimumFractionDigits: 1, maximumFractionDigits: 1 });

/** Microseconds as milliseconds, to a tenth: `12.3 ms`. */
export const ms = (micros: number) => `${decimal.format(micros / 1000)} ms`;

/** What each hop is, in words. */
export const hopWords: Record<string, string> = {
  hub: "the hub's whole call",
  link: "over the machine's link, as the hub timed it",
  machine: "on the machine, as its link timed it",
  adapter: "devagotchi mcp's whole call",
  ipc: "to the broker and back",
  broker: "the broker's work",
  render: "the document's render child",
};

/** The whole call's time: its `hub` hop, else the first. */
export const took = (hops: HopTime[]) => (hops.find((hop) => hop.name === "hub") ?? hops[0])?.micros;

/** `hub 12.0 ms · link 9.0 ms · …`, outermost first. */
export const hopsText = (hops: HopTime[]) => hops.map((hop) => `${hop.name} ${ms(hop.micros)}`).join(" · ");
