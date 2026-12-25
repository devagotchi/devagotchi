<!-- MapNode: one stop on a ConnectionMap: its visual, its name and how it is, with SvelteFlow's handles where the links join. -->
<script module lang="ts">
  import type { VisualKind } from "../../blocks/Visual/Visual.variants.ts";

  export type MapStop = { title: string; detail: string; kind: VisualKind; live?: boolean; first?: boolean; last?: boolean };
</script>

<script lang="ts">
  import { Handle, Position, type Node, type NodeProps } from "@xyflow/svelte";
  import Visual from "../../blocks/Visual/Visual.svelte";
  import Pulse from "../../primitives/Pulse/Pulse.svelte";

  let { data }: NodeProps<Node<MapStop, "stop">> = $props();
</script>

<div class="stop" data-live={data.live === undefined ? "none" : data.live ? "yes" : "no"}>
  {#if !data.first}
    <Handle type="target" position={Position.Left} isConnectable={false} />
  {/if}
  <Visual kind={data.kind} size="small" />
  <div class="words">
    <strong class="title">{data.title}</strong>
    {#if data.live === undefined}
      <span class="detail">{data.detail}</span>
    {:else}
      <Pulse label={data.detail} tone={data.live ? "live" : "danger"} />
    {/if}
  </div>
  {#if !data.last}
    <Handle type="source" position={Position.Right} isConnectable={false} />
  {/if}
</div>

<style>
  .stop {
    display: flex;
    gap: var(--cl-space-2xs);
    align-items: center;
    padding: var(--cl-space-2xs) var(--cl-space-xs);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
    box-shadow: var(--cl-elevation-raised);
    color: var(--cl-color-fg-default);
  }

  .stop[data-live="no"] {
    border-color: var(--cl-color-danger-fg);
  }

  .words {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .title {
    font: var(--cl-type-label);
  }

  .detail {
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }
</style>
