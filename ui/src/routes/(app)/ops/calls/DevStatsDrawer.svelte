<!-- DevStatsDrawer: while dev stats is on, a drawer at the foot of every app page with the build and the newest calls, each hop in milliseconds under its request id (D4). -->
<script lang="ts">
  import type { CallSummary, DevStats } from "../../../../api/generated/ops.ts";
  import { content } from "./content.ts";
  import { hopsText } from "../hops.ts";

  interface Props {
    stats: DevStats;
    /** The newest calls, newest first. */
    calls: CallSummary[];
  }

  let { stats, calls }: Props = $props();
</script>

<details class="drawer">
  <summary class="summary">{content.drawer.summary(stats.build, calls.length)}</summary>
  <div class="body">
    {#if calls.length === 0}
      <p class="note">{content.drawer.none}</p>
    {:else}
      <ol class="list" aria-label={content.drawer.label}>
        {#each calls as call (call.seq)}
          <li class="call">
            <code class="code">{call.tool}</code>
            {#if call.request_id}<code class="code note">{call.request_id}</code>{/if}
            <span class="note">{hopsText(call.hops)}</span>
          </li>
        {/each}
      </ol>
    {/if}
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a page the hub serves at its root, from any app page -->
    <a class="link" href={content.paths.here}>{content.drawer.open}</a>
  </div>
</details>

<style>
  .drawer {
    position: fixed;
    inset-inline: 0;
    inset-block-end: 0;
    max-block-size: 50%;
    overflow: auto;
    background: var(--cl-color-bg-surface);
    border-block-start: var(--cl-line-thin) solid var(--cl-color-border-default);
    padding: var(--cl-space-2xs) var(--cl-space-s);
  }

  /* On a phone the shell's tab bar holds the bottom of the screen (AppNav): the drawer sits on it,
     the same height the layout keeps clear for it. */
  @media (width <= 80ch) {
    .drawer {
      inset-block-end: calc(var(--cl-size-target) + var(--cl-space-m) + env(safe-area-inset-bottom));
    }
  }

  .summary {
    min-block-size: var(--cl-size-target);
    display: flex;
    align-items: center;
    font: var(--cl-type-label);
    cursor: pointer;
  }

  .body {
    display: grid;
    gap: var(--cl-space-xs);
  }

  .list {
    display: grid;
    gap: var(--cl-space-2xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .call {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
  }

  .note {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .code {
    font: var(--cl-type-code);
  }

  .link {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--cl-size-target);
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
  }
</style>
