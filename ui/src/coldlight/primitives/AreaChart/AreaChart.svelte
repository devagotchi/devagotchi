<!-- AreaChart: one or several series over time as filled areas, overlapping or stacked so their top is the total, in TimeChart's frame (its legend, axes, tooltip, keyboard, table and states) on LayerChart. Each area is a LayerChart Area in its series' chart colour with its line on top, dashed from the fifth; how much the fill shows is a token for each layout. What it is for is in AreaChart.variants.ts. -->
<script lang="ts">
  import { Area } from "layerchart/svg";
  import type { ComponentProps } from "svelte";
  import TimeChart from "../TimeChart/TimeChart.svelte";
  import { meta, type AreaChartLayout, type AreaChartSize } from "./AreaChart.variants.ts";

  interface Props extends Omit<ComponentProps<typeof TimeChart>, "marks" | "stack" | "size"> {
    layout?: AreaChartLayout;
    size?: AreaChartSize;
  }

  let { layout = meta.variants.layout.default, size = meta.variants.size.default, ...rest }: Props = $props();
</script>

{#snippet areas({ series }: { series: Array<{ key: string; index: number }> })}
  {#each series as each (each.key)}
    <Area
      seriesKey={each.key}
      class="cl-area"
      line={{ class: "cl-line", "data-dash": each.index >= 4 || undefined }}
    />
  {/each}
{/snippet}

<div class="area-chart" data-layout={layout}>
  <TimeChart {...rest} {size} stack={layout === "stack"} marks={areas} />
</div>

<style>
  /* Its areas and their lines are drawn by the frame's .cl-area and .cl-line
     (TimeChart/layerchart.css); how full an area is, is its layout's. */
  .area-chart {
    min-inline-size: 0;
  }

  /* Overlapping areas are light, so the ones behind show through; stacked ones never overlap, so
     they can be fuller. */
  .area-chart[data-layout="overlap"] {
    --area-opacity: var(--cl-opacity-area);
  }

  .area-chart[data-layout="stack"] {
    --area-opacity: var(--cl-opacity-area-stacked);
  }
</style>
