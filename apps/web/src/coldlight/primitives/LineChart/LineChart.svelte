<!-- LineChart: one or several series over time as lines, in TimeChart's frame (its legend, axes, tooltip, keyboard, table and states) on LayerChart. Each line is a Spline in its series' chart colour, dashed from the fifth. What it is for is in LineChart.variants.ts. -->
<script lang="ts">
  import { Spline } from "layerchart/svg";
  import type { ComponentProps } from "svelte";
  import TimeChart from "../TimeChart/TimeChart.svelte";
  import { meta, type LineChartSize } from "./LineChart.variants.ts";

  interface Props extends Omit<ComponentProps<typeof TimeChart>, "marks" | "stack" | "size"> {
    size?: LineChartSize;
  }

  let { size = meta.variants.size.default, ...rest }: Props = $props();
</script>

{#snippet lines({ series }: { series: Array<{ key: string; index: number }> })}
  {#each series as each (each.key)}
    <Spline seriesKey={each.key} class="cl-line" data-dash={each.index >= 4 || undefined} />
  {/each}
{/snippet}

<div class="line-chart">
  <TimeChart {...rest} {size} marks={lines} />
</div>

<style>
  /* Its lines are drawn by the frame's .cl-line (TimeChart/layerchart.css). */
  .line-chart {
    min-inline-size: 0;
  }
</style>
