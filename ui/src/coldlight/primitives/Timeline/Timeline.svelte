<!-- Timeline: events in the order the API gives them, on a rail, each with a mark whose tone says how it went. Its variants are in Timeline.variants.ts. -->
<script lang="ts" generics="T">
  import type { Snippet } from "svelte";
  import type { HTMLOlAttributes } from "svelte/elements";
  import { meta, type TimelineTone } from "./Timeline.variants.ts";

  interface Props extends Omit<HTMLOlAttributes, "children" | "aria-label" | "role"> {
    items: T[];
    item: Snippet<[T]>;
    key: (item: T) => string;
    label: string;
    tone?: (item: T) => TimelineTone;
    empty?: Snippet;
  }

  let { items, item, key, label, tone, empty, ...rest }: Props = $props();

  const toneOf = (entry: T): TimelineTone => tone?.(entry) ?? meta.variants.tone.default;
</script>

{#if items.length === 0 && empty}
  {@render empty()}
{:else}
  <!-- role="list" brings back the semantics that list-style: none removes in Safari. -->
  <ol {...rest} class="timeline" role="list" aria-label={label}>
    {#each items as entry (key(entry))}
      <li class="entry" data-tone={toneOf(entry)}>
        <span class="mark" aria-hidden="true"></span>
        <div class="body">{@render item(entry)}</div>
      </li>
    {/each}
  </ol>
{/if}

<style>
  /* A rail runs down the first column from the first mark to the last; each event's mark sits on
     it, level with the event's first line. A tone names the mark's ring and fill, and for an event
     that went wrong, a tinted ground behind its words. */
  .timeline {
    --mark: var(--cl-space-xs);
    --column: var(--cl-space-s);
    --pad: var(--cl-space-2xs);
    --mark-top: calc((var(--cl-step-0) * var(--cl-leading-normal) - var(--mark)) / 2);
    --mark-middle: calc(var(--pad) + var(--mark-top) + var(--mark) / 2);

    display: flex;
    flex-direction: column;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .entry {
    position: relative;
    display: grid;
    grid-template-columns: var(--column) minmax(0, 1fr);
    gap: var(--cl-space-xs);
    padding-block: var(--pad);
  }

  .entry::before {
    content: "";
    position: absolute;
    inset-block: 0;
    inset-inline-start: calc((var(--column) - var(--cl-line-thick)) / 2);
    border-inline-start: var(--cl-line-thick) solid var(--cl-color-border-default);
  }

  .entry:first-child::before {
    inset-block-start: var(--mark-middle);
  }

  .entry:last-child::before {
    inset-block-end: calc(100% - var(--mark-middle));
  }

  .mark {
    position: relative;
    box-sizing: border-box;
    justify-self: center;
    inline-size: var(--mark);
    block-size: var(--mark);
    margin-block-start: var(--mark-top);
    border: var(--cl-line-thick) solid var(--ring);
    border-radius: var(--cl-radius-pill);
    background: var(--fill);
  }

  .body {
    min-inline-size: 0;
    border-radius: var(--cl-radius-m);
  }

  .entry[data-tone="neutral"] {
    --ring: var(--cl-color-fg-muted);
    --fill: var(--cl-color-bg-surface);
  }

  .entry[data-tone="success"] {
    --ring: var(--cl-color-success-fg);
    --fill: var(--cl-color-success-fg);
  }

  .entry[data-tone="pending"] {
    --ring: var(--cl-color-pending-fg);
    --fill: var(--cl-color-bg-surface);
  }

  .entry[data-tone="warning"] {
    --ring: var(--cl-color-warning-fg);
    --fill: var(--cl-color-warning-fg);
  }

  .entry[data-tone="danger"] {
    --ring: var(--cl-color-danger-fg);
    --fill: var(--cl-color-danger-fg);
  }

  .entry[data-tone="warning"] .body,
  .entry[data-tone="danger"] .body {
    padding: var(--cl-space-3xs) var(--cl-space-2xs);
    margin-inline-start: calc(-1 * var(--cl-space-2xs));
  }

  .entry[data-tone="warning"] .body {
    background: var(--cl-color-warning-subtle);
  }

  .entry[data-tone="danger"] .body {
    background: var(--cl-color-danger-subtle);
  }
</style>
