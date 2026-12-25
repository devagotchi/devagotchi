import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "RouteMap",
  level: "pattern",
  summary:
    "Who reaches which outside service through the hub, as a map the person edits (SvelteFlow): AI apps, apps and agents on the left, services on the right, a line for each route.",
  use: "Managing routes: drawing a line from an app to a service grants the route, removing it takes it away, and picking either end opens its panel with every route as a checkbox and the screen's own settings for it.",
  avoid: "Showing a setup without changing it (use ConnectionMap). More than about a dozen on a side (add a search and a list beside it).",
  variants: {
    height: {
      description: "How much room the map takes.",
      default: "tall",
      values: {
        compact: "A card on a dashboard.",
        tall: "The one picture of a screen.",
      },
    },
  },
  props: [
    { name: "label", type: "string", required: true, description: "What the map is (Routes), its accessible name." },
    { name: "summary", type: "string", required: true, description: "The map in words, shown under it (3 apps reach 4 services through your hub)." },
    { name: "reachers", type: "Array<{ id; title; detail; kind: 'ai' | 'app' }>", required: true, description: "What calls out: AI apps and agents (kind ai), apps with their keys (kind app)." },
    { name: "services", type: "Array<{ id; title; detail }>", required: true, description: "The outside services the hub holds a connection to." },
    { name: "routes", type: "Array<{ from; to; live? }>", required: true, description: "Who may reach what: from a reacher's id to a service's id, live while calls go through it." },
    { name: "words", type: "RouteMapWords", required: true, description: "The panel's words: reaches, reachedBy, close, nothing, and routes(count) for each end." },
    { name: "onroute", type: "(route) => void", required: true, description: "The person asked for a route (a line drawn, a box ticked). The map draws it once `routes` has it: the screen grants it first." },
    { name: "onunroute", type: "(route) => void", required: true, description: "The person took a route away (a line deleted, a box cleared). The map drops it once `routes` no longer has it." },
    { name: "details", type: "Snippet<[id]>", description: "More of the picked end's settings, under its routes in the panel: a service's key, an app's limits." },
    { name: "height", type: "'compact' | 'tall'", description: "See the height variants." },
  ],
  a11y: "A figure named by its label, with its summary in words. Every end is a button (Tab, then Enter) that opens a panel named after it, where each possible route is a labelled checkbox: everything a line does, a keyboard does there. A picked line is deleted with Backspace.",
  example:
    '<RouteMap label="Routes" summary="2 apps reach 3 services" {reachers} {services} {routes} words={…} onroute={grant} onunroute={revoke} />',
} as const satisfies ComponentMeta;

export type RouteMapHeight = keyof typeof meta.variants.height.values;

/** The panel's words, given by the screen (no text is written inside a component). */
export interface RouteMapWords {
  /** Over a reacher's routes: "Can reach". */
  reaches: string;
  /** Over a service's routes: "Reached by". */
  reachedBy: string;
  /** The panel's close button. */
  close: string;
  /** A panel with nothing to route to yet. */
  nothing: string;
  /** How many routes touch an end, for a screen reader: "Reaches 2 services". */
  routes: (count: number, side: "reacher" | "service") => string;
}
