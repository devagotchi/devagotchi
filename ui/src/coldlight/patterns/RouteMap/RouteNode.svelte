<!-- RouteNode: one end of routes on a RouteMap: an AI app, an app or an agent on the left, with the handle a line is drawn from; a service on the right, with the handle a line is drawn to. The card itself is a button that opens its panel, and moves like every surface that can be picked up. -->
<script module lang="ts">
  export type RouteStop = {
    title: string;
    detail: string;
    side: "reacher" | "service";
    /** How it is drawn: an AI, or its initial. */
    look: "ai" | "initial";
    initial: string;
    picked: boolean;
    /** How many routes touch it, in words for the screen reader ("reaches 2 services"). */
    reach: string;
    step: number;
    pick: () => void;
  };
</script>

<script lang="ts">
  import { Handle, Position, type Node, type NodeProps } from "@xyflow/svelte";
  import Visual from "../../blocks/Visual/Visual.svelte";
  import { arrive, physics, sheen } from "../../motion/physics.ts";

  let { data }: NodeProps<Node<RouteStop, "stop">> = $props();
</script>

<div class="stop" data-side={data.side} {@attach arrive(data.step)}>
  {#if data.side === "service"}
    <Handle type="target" position={Position.Left} />
  {/if}
  <button
    type="button"
    class="pick nodrag"
    aria-pressed={data.picked}
    onclick={data.pick}
    {@attach physics("surface")}
    {@attach sheen()}
  >
    {#if data.look === "ai"}
      <Visual kind="ai" size="small" />
    {:else}
      <span class="initial" aria-hidden="true">{data.initial}</span>
    {/if}
    <span class="words">
      <strong class="title">{data.title}</strong>
      <span class="detail">{data.detail}</span>
      <span class="said">{data.reach}</span>
    </span>
  </button>
  {#if data.side === "reacher"}
    <Handle type="source" position={Position.Right} />
  {/if}
</div>

<style>
  .stop {
    position: relative;
  }

  .pick {
    display: flex;
    gap: var(--cl-space-2xs);
    align-items: center;
    min-inline-size: calc(var(--cl-space-3xl) * 3);
    padding: var(--cl-space-2xs) var(--cl-space-xs);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
    background-image: radial-gradient(circle at var(--sheen-x, 50%) var(--sheen-y, 50%), var(--sheen, transparent), transparent 60%);
    box-shadow: var(--cl-elevation-raised);
    color: var(--cl-color-fg-default);
    text-align: start;
    cursor: pointer;
    transition:
      border-color var(--cl-duration-fast) var(--cl-easing-standard),
      box-shadow var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .pick:hover {
    box-shadow: var(--cl-elevation-lift);
  }

  .pick[aria-pressed="true"] {
    border-color: var(--cl-color-accent-fg);
    box-shadow: var(--cl-elevation-lift);
  }

  .pick:focus-visible {
    outline: var(--cl-line-thick) solid var(--cl-color-border-focus);
    outline-offset: var(--cl-line-thick);
  }

  .stop[data-side="reacher"] .pick {
    padding-inline-end: var(--cl-space-s);
  }

  .stop[data-side="service"] .pick {
    padding-inline-start: var(--cl-space-s);
  }

  .initial {
    display: grid;
    place-items: center;
    inline-size: var(--cl-size-target);
    block-size: var(--cl-size-target);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-accent-subtle);
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-title);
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

  /* Said to a screen reader, not shown: the map shows it as lines. */
  .said {
    position: absolute;
    inline-size: var(--cl-line-thin);
    block-size: var(--cl-line-thin);
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }
</style>
