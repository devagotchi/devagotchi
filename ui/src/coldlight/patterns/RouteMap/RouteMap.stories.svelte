<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import RouteMap from "./RouteMap.svelte";
  import { meta, type RouteMapWords } from "./RouteMap.variants.ts";
  import type { Reacher, Route, Service } from "./routes.ts";

  const { Story } = defineMeta({
    title: "Patterns/RouteMap",
    component: RouteMap,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const reachers: Reacher[] = [
    { id: "claude", title: "Claude", detail: "AI app", kind: "ai" },
    { id: "codex", title: "Codex", detail: "AI app", kind: "ai" },
    { id: "shop", title: "Lovable shop", detail: "App, key ending 4f2a", kind: "app" },
  ];
  const services: Service[] = [
    { id: "resend", title: "Resend", detail: "Email, connected" },
    { id: "stripe", title: "Stripe", detail: "Payments, connected" },
    { id: "github", title: "GitHub", detail: "Code, connected" },
    { id: "supabase", title: "Supabase", detail: "Database, connected" },
  ];
  const words: RouteMapWords = {
    reaches: "Can reach",
    reachedBy: "Reached by",
    close: "Close",
    nothing: "Nothing to route to yet: connect a service first.",
    routes: (count, side) => (side === "reacher" ? `Reaches ${count} services` : `Reached by ${count}`),
  };
  const sentence = (routes: Route[]) => {
    const from = new Set(routes.map((route) => route.from)).size;
    const to = new Set(routes.map((route) => route.to)).size;
    return routes.length === 0 ? "Nothing reaches a service yet: draw a line from an app to a service." : `${from} of ${reachers.length} reach ${to} of ${services.length} services through your hub`;
  };
</script>

<script lang="ts">
  // As the screen does it: a route asked for is granted by the hub, then drawn.
  let routes = $state<Route[]>([
    { from: "claude", to: "resend", live: true },
    { from: "claude", to: "github" },
    { from: "shop", to: "stripe", live: true },
    { from: "shop", to: "resend" },
  ]);
  const grant = (route: Route) => setTimeout(() => (routes = [...routes, route]), 180);
  const revoke = (route: Route) => (routes = routes.filter((r) => !(r.from === route.from && r.to === route.to)));
</script>

<Story name="Draw a line to grant a route" asChild>
  <RouteMap label="Routes" summary={sentence(routes)} {reachers} {services} {routes} {words} onroute={grant} onunroute={revoke}>
    {#snippet details(id)}
      <p class="said">Settings for {id} go here: a service's key and its test, an app's limits.</p>
    {/snippet}
  </RouteMap>
</Story>

<Story name="Nothing routed yet, compact" asChild>
  <RouteMap
    label="Routes"
    summary={sentence([])}
    {reachers}
    {services}
    routes={[]}
    {words}
    height="compact"
    onroute={() => {}}
    onunroute={() => {}}
  />
</Story>

<style>
  .said {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-text-muted);
  }
</style>
