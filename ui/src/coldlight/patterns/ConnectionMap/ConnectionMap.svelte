<!-- ConnectionMap: the person's whole setup as a live map on SvelteFlow: them, the AI apps they connected, the hub, and their machines, each link flowing while it is live. Read-only: nothing on it moves or connects. Its variants are in ConnectionMap.variants.ts. -->
<script lang="ts">
  import "@xyflow/svelte/dist/style.css";
  import { SvelteFlow, type Edge, type Node } from "@xyflow/svelte";
  import type { HTMLAttributes } from "svelte/elements";
  import { meta, type ConnectionMapHeight } from "./ConnectionMap.variants.ts";
  import MapNode, { type MapStop } from "./MapNode.svelte";

  export interface Stop {
    id: string;
    title: string;
    detail: string;
    live?: boolean;
  }

  interface Props extends Omit<HTMLAttributes<HTMLElement>, "children"> {
    label: string;
    summary: string;
    person: Stop;
    apps: Stop[];
    hub: Stop;
    machines: Stop[];
    height?: ConnectionMapHeight;
  }

  let { label, summary, person, apps, hub, machines, height = meta.variants.height.default, ...rest }: Props = $props();

  const nodeTypes = { stop: MapNode };
  const column = (index: number) => index * 250;
  const row = (index: number, count: number) => (index - (count - 1) / 2) * 96;

  const nodes = $derived.by(() => {
    const at = (stop: Stop, kind: MapStop["kind"], x: number, y: number, extra: Partial<MapStop> = {}): Node<MapStop, "stop"> => ({
      id: stop.id,
      type: "stop",
      position: { x, y },
      data: { title: stop.title, detail: stop.detail, kind, live: stop.live, ...extra },
      draggable: false,
      selectable: false,
      connectable: false,
    });
    return [
      at(person, "person", column(0), 0, { first: true }),
      ...apps.map((app, index) => at(app, "ai", column(1), row(index, apps.length))),
      at(hub, "hub", column(2), 0),
      ...machines.map((machine, index) => at(machine, "machine", column(3), row(index, machines.length), { last: true })),
    ];
  });

  const edges = $derived.by(() => {
    const link = (from: string, to: string, live: boolean): Edge => ({ id: `${from}-${to}`, source: from, target: to, animated: live, selectable: false });
    const middle = apps.length > 0 ? apps : [];
    return [
      ...(middle.length > 0
        ? [...middle.map((app) => link(person.id, app.id, true)), ...middle.map((app) => link(app.id, hub.id, true))]
        : [link(person.id, hub.id, false)]),
      ...machines.map((machine) => link(hub.id, machine.id, machine.live === true)),
    ];
  });
</script>

<figure {...rest} class="map" data-height={height} aria-label={label}>
  <div class="flow">
    <SvelteFlow
      {nodes}
      {edges}
      {nodeTypes}
      fitView
      nodesDraggable={false}
      nodesConnectable={false}
      elementsSelectable={false}
      panOnDrag={false}
      zoomOnScroll={false}
      zoomOnDoubleClick={false}
      preventScrolling={false}
    />
  </div>
  <figcaption class="summary">{summary}</figcaption>
</figure>

<style>
  .map {
    display: grid;
    gap: var(--cl-space-2xs);
    margin: 0;
  }

  /* SvelteFlow reads these from any box around it: its edges, handles and nodes in the theme. */
  .flow {
    --xy-background-color: transparent;
    --xy-edge-stroke: var(--cl-color-accent-fg);
    --xy-edge-stroke-width: 2;
    --xy-handle-background-color: var(--cl-color-accent-fg);
    --xy-handle-border-color: var(--cl-color-bg-surface);
    --xy-node-background-color: transparent;
    --xy-node-border: none;
    --xy-node-boxshadow-default: none;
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
    block-size: calc(var(--cl-space-3xl) * 2.5);
  }

  .map[data-height="tall"] .flow {
    block-size: calc(var(--cl-space-3xl) * 4);
  }

  .summary {
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }
</style>
