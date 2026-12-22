<!-- Sparkline: the shape of a series over time in a small line and its area, drawn in as it appears; its words say what it is and where it ended. Its variants are in Sparkline.variants.ts. -->
<script lang="ts">
  import type { HTMLAttributes } from "svelte/elements";
  import { meta, type SparklineCaption, type SparklineTone } from "./Sparkline.variants.ts";

  interface Props extends Omit<HTMLAttributes<HTMLElement>, "children"> {
    values: number[];
    label: string;
    valueText: string;
    tone?: SparklineTone;
    caption?: SparklineCaption;
  }

  let { values, label, valueText, tone = meta.variants.tone.default, caption = meta.variants.caption.default, ...rest }: Props = $props();

  // A 100 by 32 box; the line keeps a margin so its stroke is never cut at the edges.
  const points = $derived.by(() => {
    if (values.length === 0) return [] as Array<[number, number]>;
    const high = Math.max(...values, 1);
    const step = values.length > 1 ? 100 / (values.length - 1) : 0;
    return values.map((value, index) => [index * step, 30 - (Math.max(value, 0) / high) * 28] as [number, number]);
  });
  const line = $derived(points.map(([x, y], index) => `${index === 0 ? "M" : "L"}${x.toFixed(2)},${y.toFixed(2)}`).join(" "));
  const area = $derived(points.length > 1 ? `${line} L100,32 L0,32 Z` : "");
</script>

<figure {...rest} class="sparkline" data-tone={tone} data-caption={caption}>
  <svg viewBox="0 0 100 32" preserveAspectRatio="none" role="img" aria-label="{label}: {valueText}">
    {#if area}
      <path class="area" d={area} />
      <path class="line" d={line} pathLength="1" />
    {/if}
  </svg>
  <figcaption><span class="label">{label}</span> <span class="value">{valueText}</span></figcaption>
</figure>

<style>
  .sparkline {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
  }

  svg {
    inline-size: 100%;
    block-size: var(--cl-space-xl);
    overflow: visible;
  }

  .area {
    fill: var(--tone);
    fill-opacity: var(--cl-opacity-disabled);
  }

  .line {
    fill: none;
    stroke: var(--tone);
    stroke-width: var(--cl-line-thick);
    stroke-linejoin: round;
    stroke-linecap: round;
    vector-effect: non-scaling-stroke;
    stroke-dasharray: 1;
    animation: draw calc(var(--cl-duration-normal) * 5) var(--cl-easing-standard) both;
  }

  figcaption {
    display: flex;
    justify-content: space-between;
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .value {
    color: var(--cl-color-fg-default);
    font-variant-numeric: tabular-nums;
  }

  /* Its words stay its image's name; only the visible line under it goes, where the figure beside
     it already says the same (a stat tile). */
  .sparkline[data-caption="shown"] figcaption {
    display: flex;
  }

  .sparkline[data-caption="hidden"] figcaption {
    display: none;
  }

  .sparkline[data-tone="accent"] {
    --tone: var(--cl-color-chart-series-1);
  }

  .sparkline[data-tone="live"] {
    --tone: var(--cl-color-chart-series-2);
  }

  .sparkline[data-tone="pending"] {
    --tone: var(--cl-color-chart-series-3);
  }

  .sparkline[data-tone="danger"] {
    --tone: var(--cl-color-chart-series-4);
  }

  @keyframes draw {
    from {
      stroke-dashoffset: 1;
    }

    to {
      stroke-dashoffset: 0;
    }
  }
</style>
