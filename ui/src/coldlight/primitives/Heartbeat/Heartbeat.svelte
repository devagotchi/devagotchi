<!-- Heartbeat: who holds a piece of work and whether they are still heard from: a mark that beats while they answer, their name, and how long ago they last did. Still under reduced motion. Its variants are in Heartbeat.variants.ts. -->
<script lang="ts">
  import type { HTMLAttributes } from "svelte/elements";
  import { meta, type HeartbeatState } from "./Heartbeat.variants.ts";

  interface Props extends Omit<HTMLAttributes<HTMLSpanElement>, "children"> {
    who: string;
    detail?: string;
    datetime?: string;
    state?: HeartbeatState;
  }

  let { who, detail, datetime, state = meta.variants.state.default, ...rest }: Props = $props();
</script>

<span {...rest} class="heartbeat" data-state={state}>
  <span class="mark" aria-hidden="true"></span>
  <span class="who">{who}</span>
  {#if detail}
    {#if datetime}
      <time class="detail" {datetime}>{detail}</time>
    {:else}
      <span class="detail">{detail}</span>
    {/if}
  {/if}
</span>

<style>
  .heartbeat {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-3xs) var(--cl-space-2xs);
    min-inline-size: 0;
  }

  .mark {
    position: relative;
    flex: none;
    inline-size: var(--cl-space-xs);
    block-size: var(--cl-space-xs);
    border: var(--cl-line-thick) solid var(--mark);
    border-radius: var(--cl-radius-pill);
    background: var(--fill);
  }

  /* The ring that beats out from a live mark; unseen at rest, so it is gone under reduced motion. */
  .mark::after {
    content: "";
    position: absolute;
    inset: calc(var(--cl-line-thick) * -1);
    border: var(--cl-line-thin) solid var(--mark);
    border-radius: var(--cl-radius-pill);
    opacity: 0;
  }

  .who {
    font: var(--cl-type-label);
    overflow-wrap: anywhere;
  }

  .detail {
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .heartbeat[data-state="live"] {
    --mark: var(--cl-color-success-fg);
    --fill: var(--cl-color-effect-spark);
  }

  .heartbeat[data-state="live"] .mark::after {
    animation: beat calc(var(--cl-duration-normal) * 7) var(--cl-easing-standard) infinite;
  }

  .heartbeat[data-state="silent"] {
    --mark: var(--cl-color-fg-muted);
    --fill: var(--cl-color-none);
  }

  .heartbeat[data-state="lapsed"] {
    --mark: var(--cl-color-danger-fg);
    --fill: var(--cl-color-danger-subtle);
  }

  .heartbeat[data-state="lapsed"] .detail {
    color: var(--cl-color-danger-fg);
  }

  @keyframes beat {
    from {
      opacity: var(--cl-opacity-disabled);
      scale: 1;
    }

    to {
      opacity: 0;
      scale: 2.4;
    }
  }
</style>
