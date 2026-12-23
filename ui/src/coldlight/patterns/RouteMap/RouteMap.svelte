<!-- RouteMap: who reaches which outside service through the hub, as a map the person edits (SvelteFlow). A line is a route: drawing one asks for it (onroute), deleting one takes it away (onunroute), and the map shows only what `routes` holds, so it never draws a route the hub has not granted. Picking an end opens its panel: every route it could have as a checkbox, and the screen's own settings for it. Its variants are in RouteMap.variants.ts. -->
<script lang="ts">
  import "@xyflow/svelte/dist/style.css";
  import { SvelteFlow, type Connection, type Edge, type Node } from "@xyflow/svelte";
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";
  import RouteNode, { type RouteStop } from "./RouteNode.svelte";
  import Refit from "./Refit.svelte";
  import RoutePanel from "./RoutePanel.svelte";
  import { meta, type RouteMapHeight, type RouteMapWords } from "./RouteMap.variants.ts";
  import { canRoute, ends, initial, routeId, type Reacher, type Route, type Service } from "./routes.ts";

  interface Props extends Omit<HTMLAttributes<HTMLElement>, "children"> {
    label: string;
    summary: string;
    reachers: Reacher[];
    services: Service[];
    routes: Route[];
    words: RouteMapWords;
    onroute: (route: Route) => void;
    onunroute: (route: Route) => void;
    details?: Snippet<[string]>;
    height?: RouteMapHeight;
  }

  let {
    label,
    summary,
    reachers,
    services,
    routes,
    words,
    onroute,
    onunroute,
    details,
    height = meta.variants.height.default,
    ...rest
  }: Props = $props();

  let picked = $state<string | undefined>();

  const nodeTypes = { stop: RouteNode };
  const GAP = 460;
  const row = (index: number, count: number) => (index - (count - 1) / 2) * 92;
  const pick = (id: string) => () => (picked = picked === id ? undefined : id);

  let nodes = $derived.by(() => {
    const stop = (id: string, data: RouteStop, x: number, y: number): Node<RouteStop, "stop"> => ({
      id,
      type: "stop",
      position: { x, y },
      data,
      draggable: false,
      deletable: false,
      selectable: false,
    });
    const count = (id: string) => ends(routes, id).size;
    return [
      ...reachers.map((reacher, index) =>
        stop(
          reacher.id,
          {
            title: reacher.title,
            detail: reacher.detail,
            side: "reacher",
            look: reacher.kind === "ai" ? "ai" : "initial",
            initial: initial(reacher.title),
            picked: picked === reacher.id,
            reach: words.routes(count(reacher.id), "reacher"),
            step: index,
            pick: pick(reacher.id),
          },
          0,
          row(index, reachers.length),
        ),
      ),
      ...services.map((service, index) =>
        stop(
          service.id,
          {
            title: service.title,
            detail: service.detail,
            side: "service",
            look: "initial",
            initial: initial(service.title),
            picked: picked === service.id,
            reach: words.routes(count(service.id), "service"),
            step: reachers.length + index,
            pick: pick(service.id),
          },
          GAP,
          row(index, services.length),
        ),
      ),
    ];
  });

  let edges = $derived<Edge[]>(
    routes.map((route) => ({
      id: routeId(route),
      source: route.from,
      target: route.to,
      animated: route.live === true,
      data: { from: route.from, to: route.to },
    })),
  );

  const allowed = (from: string, to: string) => canRoute(routes, reachers, services, from, to);
  const asked = (connection: Connection): false => {
    if (allowed(connection.source, connection.target)) onroute({ from: connection.source, to: connection.target });
    // The line is drawn once `routes` has it, never by the map on its own.
    return false;
  };
  const deleting = async ({ edges: gone }: { edges: Edge[] }) => {
    for (const edge of gone) onunroute({ from: edge.source, to: edge.target });
    return false;
  };

  const end = $derived(
    picked === undefined
      ? undefined
      : (reachers.find((reacher) => reacher.id === picked) ?? services.find((service) => service.id === picked)),
  );
  const side = $derived(picked !== undefined && reachers.some((reacher) => reacher.id === picked) ? "reacher" : "service");
  const others = $derived<Array<Reacher | Service>>(side === "reacher" ? services : reachers);
  const joined = $derived(picked === undefined ? new Set<string>() : ends(routes, picked));
  const toggle = (other: string, on: boolean) => {
    if (picked === undefined) return;
    const route = side === "reacher" ? { from: picked, to: other } : { from: other, to: picked };
    if (on) onroute(route);
    else onunroute(route);
  };
</script>

<figure {...rest} class="map" data-height={height} aria-label={label}>
  <div class="stage" data-panel={end ? "open" : "closed"}>
    <div class="flow">
      <SvelteFlow
        bind:nodes
        bind:edges
        {nodeTypes}
        fitView
        nodesDraggable={false}
        nodesConnectable
        elementsSelectable
        isValidConnection={(connection) => allowed(connection.source, connection.target)}
        onbeforeconnect={asked}
        onbeforedelete={deleting}
        onpaneclick={() => (picked = undefined)}
        zoomOnScroll={false}
        preventScrolling={false}
      >
        <Refit on={end === undefined} />
      </SvelteFlow>
    </div>
    {#if end}
      <div class="side">
        {#key picked}
          <RoutePanel
            title={end.title}
            detail={end.detail}
            legend={side === "reacher" ? words.reaches : words.reachedBy}
            {others}
            {joined}
            nothing={words.nothing}
            close={words.close}
            ontoggle={toggle}
            onclose={() => (picked = undefined)}
            details={details && picked !== undefined ? extra : undefined}
          />
        {/key}
      </div>
    {/if}
  </div>
  <figcaption class="summary">{summary}</figcaption>
</figure>

{#snippet extra()}
  {#if details && picked !== undefined}{@render details(picked)}{/if}
{/snippet}

<style>
  .map {
    container-type: inline-size;
    display: grid;
    gap: var(--cl-space-2xs);
    margin: 0;
  }

  /* A picked end's panel stands beside the map on a wide screen and under it on a narrow one. */
  .stage {
    display: grid;
    gap: var(--cl-space-xs);
  }

  .stage[data-panel="closed"] {
    grid-template-columns: 1fr;
  }

  .stage[data-panel="open"] {
    grid-template-columns: 1fr;
  }

  @container (min-inline-size: 70ch) {
    .stage[data-panel="open"] {
      grid-template-columns: 1fr auto;
    }
  }

  /* SvelteFlow reads these from any box around it: its lines, handles and the line being drawn
     in the theme. A picked line is drawn in the action colour, ready for Backspace. */
  .flow {
    --xy-background-color: transparent;
    --xy-edge-stroke: var(--cl-color-accent-fg);
    --xy-edge-stroke-width: 2;
    --xy-edge-stroke-selected: var(--cl-color-action-fill);
    --xy-connectionline-stroke: var(--cl-color-action-fill);
    --xy-connectionline-stroke-width: 2;
    --xy-handle-background-color: var(--cl-color-accent-fg);
    --xy-handle-border-color: var(--cl-color-bg-surface);
    --xy-node-background-color: transparent;
    --xy-node-border: none;
    --xy-node-boxshadow-default: none;
    --xy-node-boxshadow-selected: none;
    --xy-attribution-background-color: transparent;

    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-soft);
    overflow: hidden;
  }

  /* SvelteFlow's credit stays, in a colour that can be read (its own grey is under 3:1 here). */
  .flow :global(.svelte-flow__attribution a) {
    color: var(--cl-color-fg-muted);
  }

  /* The flow is drawn in the page's mode: SvelteFlow forces its own light scheme by default, which
     would turn every token inside it (light-dark()) light on a dark page. */
  .flow :global(.svelte-flow) {
    color-scheme: inherit;
  }

  .map[data-height="compact"] .flow {
    block-size: calc(var(--cl-space-3xl) * 3);
  }

  .map[data-height="tall"] .flow {
    block-size: calc(var(--cl-space-3xl) * 5);
  }

  .summary {
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }
</style>
