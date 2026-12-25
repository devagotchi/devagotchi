<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { TimeChartWords, TimePoint } from "../TimeChart/TimeChart.variants.ts";
  import AreaChart from "./AreaChart.svelte";
  import { meta } from "./AreaChart.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/AreaChart",
    component: AreaChart,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const sizes = Object.keys(meta.variants.size.values) as Array<keyof typeof meta.variants.size.values>;
  const day = (i: number) => new Date(2026, 10, 22 + i);
  const words: TimeChartWords = {
    table: "Show the numbers",
    time: "Day",
    legend: "Where they came from",
    empty: "No sign-ups yet. They show here, by where each person came from, as people make accounts.",
    loading: "Reading sign-ups",
  };

  const sources = [
    { key: "search", label: "A search" },
    { key: "link", label: "A friend's link" },
    { key: "launch", label: "The launch post" },
    { key: "typed", label: "Typed the address" },
  ];

  const bySource: TimePoint[] = Array.from({ length: 30 }, (_, i) => ({
    at: day(i),
    values: {
      search: Math.round(6 + i * 0.4 + 2 * Math.sin(i / 2)),
      link: Math.round(3 + i * 0.2 + 2 * Math.cos(i / 3)),
      launch: Math.max(0, Math.round(14 - i * 0.8 + (i === 0 ? 10 : 0))),
      typed: Math.round(2 + i * 0.1),
    },
  }));

  const usage: TimePoint[] = Array.from({ length: 30 }, (_, i) => ({
    at: day(i),
    values: {
      calls: Math.round(800 + i * 30 + 200 * Math.sin(i / 2.5)),
      errors: Math.round(40 + 30 * Math.cos(i / 1.7)),
    },
  }));
</script>

<Story name="Overlapping" asChild>
  <AreaChart
    label="Calls and failed calls per day"
    series={[
      { key: "calls", label: "Calls" },
      { key: "errors", label: "Failed calls" },
    ]}
    points={usage}
    {words}
    summary="Calls rose through the month; failed calls stayed under one in ten."
  />
</Story>

<Story name="Stacked by where they came from" asChild>
  <AreaChart
    label="Sign-ups per day, by where they came from"
    layout="stack"
    series={sources}
    points={bySource}
    {words}
    summary="Most sign-ups now come from search; the launch post's wave has passed."
  />
</Story>

<Story name="One series" asChild>
  <AreaChart label="Calls per day" series={[{ key: "calls", label: "Calls" }]} points={usage} {words} summary="Calls rose from about 800 to 1,700 a day." />
</Story>

<Story name="Every size" asChild>
  <div class="stack">
    {#each sizes as size (size)}
      <AreaChart label="Sign-ups per day ({size})" layout="stack" series={sources} points={bySource} {words} {size} summary="Search now brings most sign-ups." />
    {/each}
  </div>
</Story>

<Story name="Loading" asChild>
  <AreaChart label="Sign-ups per day" layout="stack" series={sources} points={[]} {words} state="loading" />
</Story>

<Story name="Empty" asChild>
  <AreaChart label="Sign-ups per day" layout="stack" series={sources} points={[]} {words} />
</Story>

<Story name="Right to left" asChild>
  <div dir="rtl" lang="ar">
    <AreaChart
      label="التسجيلات يوميًا حسب المصدر"
      layout="stack"
      series={[
        { key: "search", label: "بحث" },
        { key: "link", label: "رابط" },
      ]}
      points={bySource}
      words={{ table: "اعرض الأرقام", time: "اليوم", legend: "المصادر" }}
      summary="البحث يجلب معظم التسجيلات الآن."
    />
  </div>
</Story>

<style>
  .stack {
    display: grid;
    gap: var(--cl-space-m);
  }
</style>
