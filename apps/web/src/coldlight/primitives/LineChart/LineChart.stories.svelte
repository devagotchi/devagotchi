<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Card from "../Card/Card.svelte";
  import type { TimeChartWords, TimePoint } from "../TimeChart/TimeChart.variants.ts";
  import LineChart from "./LineChart.svelte";
  import { meta } from "./LineChart.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/LineChart",
    component: LineChart,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const sizes = Object.keys(meta.variants.size.values) as Array<keyof typeof meta.variants.size.values>;
  const day = (i: number) => new Date(2026, 10, 22 + i);
  const words: TimeChartWords = {
    table: "Show the numbers",
    time: "Day",
    legend: "Lines",
    empty: "No visits yet. They show here once the site counts its first visitor.",
    loading: "Reading visits",
  };

  const daily: TimePoint[] = Array.from({ length: 30 }, (_, i) => ({
    at: day(i),
    values: {
      visitors: Math.round(120 + i * 6 + 40 * Math.sin(i / 2.2)),
      signups: Math.round(8 + i * 0.6 + 4 * Math.cos(i / 3)),
      paid: Math.round(2 + i * 0.25),
    },
  }));

  const signupsOnly = daily.map((point) => ({ at: point.at, values: { signups: point.values.signups ?? null } }));

  const gaps: TimePoint[] = daily.map((point, i) => ({ at: point.at, values: { calls: i > 11 && i < 15 ? null : (point.values.visitors ?? 0) * 3 } }));

  const series = [
    { key: "visitors", label: "Visitors" },
    { key: "signups", label: "Sign-ups" },
    { key: "paid", label: "Paid" },
  ];

  const many = Array.from({ length: 6 }, (_, s) => ({ key: `s${s}`, label: `AI app ${s + 1}` }));
  const manyPoints: TimePoint[] = Array.from({ length: 14 }, (_, i) => ({
    at: day(i),
    values: Object.fromEntries(many.map((each, s) => [each.key, Math.round(20 + s * 12 + 10 * Math.sin((i + s) / 2))])),
  }));
</script>

<Story name="One series" asChild>
  <LineChart label="Sign-ups per day" series={[{ key: "signups", label: "Sign-ups" }]} points={signupsOnly} {words} summary="Sign-ups rose from 12 to 25 a day over the month." />
</Story>

<Story name="Several series" asChild>
  <LineChart label="Visitors, sign-ups and paid customers per day" {series} points={daily} {words} summary="Visitors doubled over the month; sign-ups and paid customers rose with them." />
</Story>

<Story name="Six series dashed from the fifth" asChild>
  <LineChart label="Calls by AI app per day" series={many} points={manyPoints} {words} summary="AI app 6 makes the most calls every day; all six move together." />
</Story>

<Story name="With a gap where nothing was measured" asChild>
  <LineChart label="Calls per day" series={[{ key: "calls", label: "Calls" }]} points={gaps} {words} formatValue={(value) => `${value.toLocaleString("en")} calls`} summary="Calls were not counted from 4 to 6 December; before and after, they rose." />
</Story>

<Story name="Every size" asChild>
  <div class="stack">
    {#each sizes as size (size)}
      <LineChart label="Sign-ups per day ({size})" series={[{ key: "signups", label: "Sign-ups" }]} points={signupsOnly} {words} {size} summary="Sign-ups rose from 12 to 25 a day." />
    {/each}
  </div>
</Story>

<Story name="In a card" asChild>
  <div class="phone">
    <Card title="Visitors and sign-ups" description="The last 30 days.">
      <LineChart label="Visitors and sign-ups" labelHidden series={series.slice(0, 2)} points={daily} {words} size="compact" summary="Visitors doubled; sign-ups followed." />
    </Card>
  </div>
</Story>

<Story name="Loading" asChild>
  <LineChart label="Visitors per day" {series} points={[]} {words} state="loading" />
</Story>

<Story name="Empty" asChild>
  <LineChart label="Visitors per day" {series} points={[]} {words} />
</Story>

<Story name="Right to left" asChild>
  <div dir="rtl" lang="ar">
    <LineChart
      label="الزوار والتسجيلات يوميًا"
      series={[
        { key: "visitors", label: "الزوار" },
        { key: "signups", label: "التسجيلات" },
      ]}
      points={daily}
      words={{ table: "اعرض الأرقام", time: "اليوم", legend: "الخطوط" }}
      summary="تضاعف عدد الزوار خلال الشهر."
    />
  </div>
</Story>

<style>
  .stack {
    display: grid;
    gap: var(--cl-space-m);
  }

  .phone {
    max-inline-size: 48ch;
  }
</style>
