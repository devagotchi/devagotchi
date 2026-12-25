// A call's hops as the ops screens show them (dev build and diagnostics, D4): each hop's
// time in milliseconds, from the microseconds the engine records (`devagotchi_contracts::Hop`).

import type { HopTime } from "../../../api/generated/ops.ts";
import type { WaterfallStep } from "#coldlight/primitives/Waterfall/Waterfall.variants.ts";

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

/** A call's hops as a waterfall's steps (the same one the request trace draws): the hub's whole
 * call first, then each hop inside the one before it, outermost first. A hop is timed as a whole
 * by the process it ran in, so it is drawn centred in the hop around it, as the engine places it
 * (`ops/observe/traces/service.rs`, `hops`). */
export function hopSteps(hops: HopTime[]): WaterfallStep[] {
  const hub = hops.find((hop) => hop.name === "hub");
  // A hop is inside every hop that took longer: outermost first, whatever order they were recorded in.
  const inner = hops.filter((hop) => hop !== hub).sort((a, b) => b.micros - a.micros);
  const steps: WaterfallStep[] = [];
  let around = (hub ?? inner[0])?.micros ?? 0;
  let start = 0;
  if (hub) steps.push({ id: "hub", name: "hub", start: 0, duration: hub.micros / 1000, depth: 0, kind: "request", detail: hopWords.hub });
  inner.forEach((hop, index) => {
    const micros = around > 0 ? Math.min(hop.micros, around) : hop.micros;
    start += Math.max(around - micros, 0) / 2;
    around = micros;
    steps.push({ id: `${index}-${hop.name}`, name: hop.name, start: start / 1000, duration: micros / 1000, depth: (hub ? 1 : 0) + index, kind: "hop", whole: true, detail: hopWords[hop.name] });
  });
  return steps;
}
