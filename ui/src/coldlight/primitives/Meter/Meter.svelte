<!-- Meter: how much of a known whole one measured value is. Its variants are in Meter.variants.ts. -->
<script lang="ts">
  import type { HTMLAttributes } from "svelte/elements";
  import { meta, type MeterTone } from "./Meter.variants.ts";

  interface Props extends Omit<HTMLAttributes<HTMLDivElement>, "children"> {
    label: string;
    value: number;
    max: number;
    valueText: string;
    tone?: MeterTone;
  }

  let { label, value, max, valueText, tone = meta.variants.tone.default, ...rest }: Props = $props();

  const id = $props.id();
  // The share drawn: never under none or over all, and none of a whole of nothing.
  const ratio = $derived(max > 0 ? Math.min(Math.max(value / max, 0), 1) : 0);
</script>

<div {...rest} class="meter" data-tone={tone}>
  <div class="words">
    <span class="label" id="{id}-label">{label}</span>
    <span class="value">{valueText}</span>
  </div>
  <div
    class="track"
    role="meter"
    aria-labelledby="{id}-label"
    aria-valuemin={0}
    aria-valuemax={Math.max(max, 0)}
    aria-valuenow={Math.min(Math.max(value, 0), Math.max(max, 0))}
    aria-valuetext={valueText}
  >
    <div class="fill" style:--ratio={ratio}></div>
  </div>
</div>

<style>
  /* A tone names the fill's colour; the track is the same for every tone. */
  .meter {
    display: grid;
    gap: var(--cl-space-3xs);
    min-inline-size: 0;
  }

  .words {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--cl-space-2xs);
    font: var(--cl-type-small);
  }

  .label {
    color: var(--cl-color-fg-default);
    overflow-wrap: anywhere;
  }

  .value {
    color: var(--cl-color-fg-muted);
    font-variant-numeric: tabular-nums;
  }

  .track {
    block-size: var(--cl-space-2xs);
    overflow: hidden;
    border-radius: var(--cl-radius-pill);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    background: var(--cl-color-bg-soft);
  }

  .fill {
    inline-size: calc(var(--ratio) * 100%);
    block-size: 100%;
    border-radius: var(--cl-radius-pill);
    background: var(--ink);
    transition: inline-size var(--cl-duration-normal) var(--cl-easing-standard);
  }

  .meter[data-tone="accent"] {
    --ink: var(--cl-color-accent-fg);
  }

  .meter[data-tone="neutral"] {
    --ink: var(--cl-color-fg-muted);
  }

  .meter[data-tone="warning"] {
    --ink: var(--cl-color-warning-fg);
  }

  @media (prefers-reduced-motion: reduce) {
    .fill {
      transition: none;
    }
  }
</style>
