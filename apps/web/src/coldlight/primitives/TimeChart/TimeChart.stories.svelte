<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { Points, Spline } from "layerchart/svg";
  import TimeChart from "./TimeChart.svelte";
  import { meta, type TimeChartWords, type TimePoint } from "./TimeChart.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/TimeChart",
    component: TimeChart,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const words: TimeChartWords = {
    table: "Show the numbers",
    time: "Week",
    legend: "Measures",
    empty: "No weeks yet.",
    loading: "Reading the weeks",
  };

  const weekly: TimePoint[] = Array.from({ length: 12 }, (_, i) => ({
    at: new Date(2026, 8, 7 + i * 7),
    values: { customers: 30 + i * 3 + (i % 3), paying: 8 + i * 2 },
  }));

  const series = [
    { key: "customers", label: "Customers" },
    { key: "paying", label: "Paying" },
  ];
</script>

{#snippet dotted({ series: shown }: { series: Array<{ key: string; index: number }> })}
  {#each shown as each (each.key)}
    <Spline seriesKey={each.key} class="cl-line" />
    <Points seriesKey={each.key} r={4} class="cl-point" />
  {/each}
{/snippet}

<Story name="With its own marks" asChild>
  <TimeChart
    label="Customers and paying customers by week"
    {series}
    points={weekly}
    {words}
    marks={dotted}
    summary="Customers doubled over twelve weeks; paying ones nearly quadrupled."
    formatTime={(at) => `Week of ${at.toLocaleDateString("en", { day: "numeric", month: "short" })}`}
    formatTick={(at) => at.toLocaleDateString("en", { day: "numeric", month: "short" })}
  />
</Story>

<Story name="Loading" asChild>
  <TimeChart label="Customers by week" {series} points={[]} {words} marks={dotted} state="loading" />
</Story>

<Story name="Empty" asChild>
  <TimeChart label="Customers by week" {series} points={[]} {words} marks={dotted} />
</Story>
