<!-- Badge: a short label for the state of something. Its variants are in Badge.variants.ts. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";
  import { meta, type BadgeTone } from "./Badge.variants.ts";

  interface Props extends Omit<HTMLAttributes<HTMLSpanElement>, "children"> {
    children: Snippet;
    tone?: BadgeTone;
  }

  let { children, tone = meta.variants.tone.default, ...rest }: Props = $props();
</script>

<span {...rest} class="badge" data-tone={tone}>
  {@render children()}
</span>

<style>
  /* A tone names a quiet background and the ink that reads on it. A label on one line where it
     fits; where it does not (a long state, a phone, a wider font), it wraps between its words inside
     its edge rather than reaching past the page's side (ui.md Q16), every word still shown. Its
     corners and edge are the family's (badge.*): a pill in glass, square in retro vector. */
  .badge {
    display: inline-flex;
    align-items: center;
    gap: var(--cl-space-3xs);
    max-inline-size: 100%;
    padding-inline: var(--cl-space-2xs);
    border: var(--cl-badge-edge-width) solid var(--edge);
    border-radius: var(--cl-badge-radius);
    background: var(--fill);
    color: var(--ink);
    font: var(--cl-type-small);
    overflow-wrap: break-word;
  }

  .badge[data-tone="neutral"] {
    --fill: var(--cl-color-bg-soft);
    --ink: var(--cl-color-fg-default);
    --edge: var(--cl-color-border-default);
  }

  .badge[data-tone="accent"] {
    --fill: var(--cl-color-accent-subtle);
    --ink: var(--cl-color-accent-fg);
    --edge: var(--cl-color-accent-subtle);
  }

  .badge[data-tone="success"] {
    --fill: var(--cl-color-success-subtle);
    --ink: var(--cl-color-success-fg);
    --edge: var(--cl-color-success-subtle);
  }

  .badge[data-tone="warning"] {
    --fill: var(--cl-color-warning-subtle);
    --ink: var(--cl-color-warning-fg);
    --edge: var(--cl-color-warning-subtle);
  }

  .badge[data-tone="pending"] {
    --fill: var(--cl-color-pending-subtle);
    --ink: var(--cl-color-pending-fg);
    --edge: var(--cl-color-pending-subtle);
  }

  .badge[data-tone="danger"] {
    --fill: var(--cl-color-danger-subtle);
    --ink: var(--cl-color-danger-fg);
    --edge: var(--cl-color-danger-subtle);
  }
</style>
