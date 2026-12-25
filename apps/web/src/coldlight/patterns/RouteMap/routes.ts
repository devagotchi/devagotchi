// What a RouteMap draws, apart from how: who reaches what. A route joins one reacher (an AI app,
// an app with its key, an agent) to one service (Resend, Stripe, GitHub …) through the hub.

export interface Reacher {
  id: string;
  title: string;
  detail: string;
  /** An AI app or agent, drawn as an AI; an app, drawn by its initial. */
  kind: "ai" | "app";
}

export interface Service {
  id: string;
  title: string;
  detail: string;
}

export interface Route {
  from: string;
  to: string;
  /** Calls went through it lately: its line flows. */
  live?: boolean;
}

export const routeId = (route: Pick<Route, "from" | "to">) => `${route.from}->${route.to}`;

/** Whether `from` may be joined to `to`: a reacher to a service, not joined already. */
export function canRoute(routes: readonly Route[], reachers: readonly Reacher[], services: readonly Service[], from: string, to: string): boolean {
  return (
    reachers.some((reacher) => reacher.id === from) &&
    services.some((service) => service.id === to) &&
    !routes.some((route) => route.from === from && route.to === to)
  );
}

/** The other end of each route that touches `id`: the services a reacher reaches, or the reachers of a service. */
export function ends(routes: readonly Route[], id: string): Set<string> {
  const found = new Set<string>();
  for (const route of routes) {
    if (route.from === id) found.add(route.to);
    if (route.to === id) found.add(route.from);
  }
  return found;
}

/** A name's first letter or digit, for a node drawn by its initial. */
export const initial = (title: string) => (title.match(/[\p{L}\p{N}]/u)?.[0] ?? "?").toUpperCase();
