<!-- BarChart: a few named amounts side by side as bars that grow into place, each in the next chart colour, with its words beside it. Its variants are in BarChart.variants.ts. -->
<script lang="ts">
  import type { HTMLAttributes } from "svelte/elements";
  import { meta, type BarChartColour } from "./BarChart.variants.ts";

  export interface Bar {
    label: string;
    value: number;
    valueText: string;
  }

  interface Props extends Omit<HTMLAttributes<HTMLUListElement>, "children"> {
    bars: Bar[];
    label: string;
    colour?: BarChartColour;
  }

  let { bars, label, colour = meta.variants.colour.default, ...rest }: Props = $props();

  const high = $derived(Math.max(1, ...bars.map((bar) => bar.value)));
</script>

<ul {...rest} class="bars" data-colour={colour} aria-label={label}>
  {#each bars as bar, index (bar.label)}
    <li class="bar" data-series={(index % 4) + 1}>
      <span class="label">{bar.label}</span>
      <span class="track" aria-hidden="true"><span class="fill" style:--ratio={Math.max(bar.value, 0) / high}></span></span>
      <span class="value">{bar.valueText}</span>
    </li>
  {/each}
</ul>

<style>
  .bars {
    display: grid;
    gap: var(--cl-space-xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .bar {
    display: grid;
    grid-template-columns: minmax(10ch, 1fr) 3fr auto;
    gap: var(--cl-space-xs);
    align-items: center;
    font: var(--cl-type-small);
  }

  .label {
    overflow: hidden;
    font-family: var(--cl-font-mono);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .value {
    min-inline-size: 8ch;
    color: var(--cl-color-fg-muted);
    font-variant-numeric: tabular-nums;
    text-align: end;
  }

  .track {
    block-size: var(--cl-space-xs);
    border-radius: var(--cl-radius-pill);
    background: var(--cl-color-bg-soft);
    overflow: hidden;
  }

  .fill {
    display: block;
    inline-size: calc(var(--ratio) * 100%);
    block-size: 100%;
    border-radius: var(--cl-radius-pill);
    background: var(--series);
    transform-origin: left center;
    animation: grow calc(var(--cl-duration-normal) * 4) var(--cl-easing-standard) both;
  }

  .bars[data-colour="series"] .bar[data-series="1"] {
    --series: var(--cl-color-chart-series-1);
  }

  .bars[data-colour="series"] .bar[data-series="2"] {
    --series: var(--cl-color-chart-series-2);
  }

  .bars[data-colour="series"] .bar[data-series="3"] {
    --series: var(--cl-color-chart-series-3);
  }

  .bars[data-colour="series"] .bar[data-series="4"] {
    --series: var(--cl-color-chart-series-4);
  }

  .bars[data-colour="accent"] {
    --series: var(--cl-color-accent-fg);
  }

  @keyframes grow {
    from {
      transform: scaleX(0);
    }

    to {
      transform: scaleX(1);
    }
  }
</style>
