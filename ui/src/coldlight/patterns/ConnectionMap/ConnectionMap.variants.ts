import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "ConnectionMap",
  level: "pattern",
  summary: "A person's whole setup as a live map: them, their AI apps, the hub and their machines, each link flowing while it is live (SvelteFlow).",
  use: "On a dashboard, so the person sees at a glance what is connected to what and what is online; the summary under it says the same in words.",
  avoid: "Editing connections (it is read-only), or more than about eight machines (use a list).",
  variants: {
    height: {
      description: "How much room the map takes.",
      default: "compact",
      values: {
        compact: "A card on a dashboard.",
        tall: "The one picture of a screen.",
      },
    },
  },
  props: [
    { name: "label", type: "string", required: true, description: "What the map is (Your setup), its accessible name." },
    { name: "summary", type: "string", required: true, description: "The map in words, shown under it (You, Claude, the hub and 2 machines, 1 online)." },
    { name: "person", type: "{ id; title; detail }", required: true, description: "The person, first on the map." },
    { name: "apps", type: "Array<{ id; title; detail }>", required: true, description: "The AI apps they connected." },
    { name: "hub", type: "{ id; title; detail }", required: true, description: "The hub." },
    { name: "machines", type: "Array<{ id; title; detail; live }>", required: true, description: "Their machines, `live` when online." },
    { name: "height", type: "'compact' | 'tall'", description: "See the height variants." },
  ],
  a11y: "A figure named by its label, with its summary as visible words; the map itself is a picture of those words. Nothing on it takes focus or moves, so the keyboard passes by.",
  example: '<ConnectionMap label="Your setup" summary="You, Claude, the hub and dabo, online" person={…} apps={…} hub={…} machines={…} />',
} as const satisfies ComponentMeta;

export type ConnectionMapHeight = keyof typeof meta.variants.height.values;
