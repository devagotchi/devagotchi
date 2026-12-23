<!-- InstallsView: Cloud Admin's Installation › Installs (ops_installs_get): the figures (installs, active today, this week and this month, new ones, their machines and boards), installs day by day by channel, platform and build, the installs' builds, channels, platforms and editions, the tools they call and the errors they meet, and one row an install, over 7, 30 or 90 days. -->
<script lang="ts">
  import type { InstallRow, InstallsAnswer, InstallsDay } from "../../../../../api/generated/ops.ts";
  import Visual from "#coldlight/blocks/Visual/Visual.svelte";
  import BarChart from "#coldlight/primitives/BarChart/BarChart.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import DataTable from "#coldlight/primitives/DataTable/DataTable.svelte";
  import type { DataChip, DataColumn } from "#coldlight/primitives/DataTable/DataTable.variants.ts";
  import Donut from "#coldlight/primitives/Donut/Donut.svelte";
  import LineChart from "#coldlight/primitives/LineChart/LineChart.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import StatTile from "#coldlight/primitives/StatTile/StatTile.svelte";
  import type { TimeChartWords, TimePoint } from "#coldlight/primitives/TimeChart/TimeChart.variants.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content as t } from "./content.ts";
  import type { InstallsState } from "./state.ts";

  interface Props {
    view: InstallsState;
    days: number;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    onrange?: (days: number) => void;
  }

  let { view, days, nav, onrange }: Props = $props();

  type Split = "channels" | "platforms" | "builds";

  /** A split of the installs day by day, as a chart's series (the latest's items, at most 6) and points. */
  function over(daily: InstallsDay[], latest: Array<{ item: string }>, split: Split) {
    const series = latest.slice(0, 6).map((share) => ({ key: share.item, label: share.item }));
    const points: TimePoint[] = daily.map((day) => ({
      at: new Date(`${day.day}T00:00:00Z`),
      values: Object.fromEntries(series.map((each) => [each.key, day[split].find((share) => share.item === each.key)?.count ?? 0])),
    }));
    return { series, points };
  }

  const words = (legend: string): TimeChartWords => ({ table: t.charts.table, time: t.charts.time, legend, empty: t.charts.empty, loading: t.charts.loading });
  const parts = (rows: Array<{ item: string; count: number }>) => rows.map((row) => ({ label: row.item, value: row.count, valueText: String(row.count) }));
  const sum = (rows: Array<{ count: number }>) => rows.reduce((total, row) => total + row.count, 0);
  const number = (value: number) => value.toLocaleString();
  const edition = (word: string) => t.editions[word] ?? word;

  const columns: Array<DataColumn<InstallRow>> = [
    { key: "install", label: t.table.columns.install, value: (row) => row.install, primary: true },
    { key: "last_day", label: t.table.columns.lastDay, value: (row) => row.last_day },
    { key: "build", label: t.table.columns.build, value: (row) => row.build },
    { key: "channel", label: t.table.columns.channel, value: (row) => row.channel },
    { key: "platform", label: t.table.columns.platform, value: (row) => row.platform },
    { key: "edition", label: t.table.columns.edition, value: (row) => row.edition, text: (row) => edition(row.edition) },
    { key: "age", label: t.table.columns.age, value: (row) => row.age_days, text: (row) => t.table.age(row.age_days), search: false },
    { key: "machines", label: t.table.columns.machines, value: (row) => row.machines, align: "end", search: false },
    { key: "boards", label: t.table.columns.boards, value: (row) => row.boards, align: "end", search: false },
    { key: "calls", label: t.table.columns.calls, value: (row) => row.calls, text: (row) => number(row.calls), align: "end", search: false },
    { key: "errors", label: t.table.columns.errors, value: (row) => row.errors, align: "end", search: false },
    { key: "reported", label: t.table.columns.reported, value: (row) => row.reported_days, align: "end", search: false },
  ];

  const chips: Array<DataChip<InstallRow>> = [
    { key: "release", label: t.table.chips.release, group: "channel", test: (row) => row.channel === "release" },
    { key: "main", label: t.table.chips.main, group: "channel", test: (row) => row.channel === "main" },
    { key: "self_hosted", label: t.table.chips.selfHosted, group: "edition", test: (row) => row.edition === "self_hosted" },
    { key: "hosted", label: t.table.chips.hosted, group: "edition", test: (row) => row.edition === "hosted" },
    { key: "errors", label: t.table.chips.errors, test: (row) => row.errors > 0 },
  ];

  function charts(answer: InstallsAnswer) {
    return [
      { title: t.charts.channels.title, legend: t.charts.channels.legend, ...over(answer.daily, answer.channels, "channels") },
      { title: t.charts.platforms.title, legend: t.charts.platforms.legend, ...over(answer.daily, answer.platforms, "platforms") },
      { title: t.charts.builds.title, legend: t.charts.builds.legend, ...over(answer.daily, answer.builds, "builds") },
    ];
  }
</script>

{#snippet range()}
  <div class="range" role="group" aria-label={t.range.label}>
    {#each t.ranges as each (each)}
      <Button emphasis={each === days ? "solid" : "outline"} tone={each === days ? "accent" : "neutral"} aria-pressed={each === days} onclick={() => onrange?.(each)}>{t.range.days(each)}</Button>
    {/each}
  </div>
{/snippet}

{#snippet help()}
  <p class="help">{t.help}</p>
{/snippet}

{#snippet nothing()}
  <p class="intro">{t.table.empty}</p>
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} action={range} helpLabel={t.how} {help}>
  {#if view.kind === "loading"}
    <p class="intro">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={t.refusals[view.error.code] ?? t.refusedTitle} live>{view.error.message}</Notice>
  {:else if !view.answer.receiving}
    <div class="off">
      <Visual kind="empty" size="large" />
      <Notice tone="info" title={t.off.title}>{t.off.body}</Notice>
    </div>
  {:else}
    {@const answer = view.answer}
    {@const perDay = answer.daily.map((day) => day.installs)}
    <Reveal>
      <div class="figures">
        <StatTile
          label={t.figures.installs}
          value={answer.installs}
          upIs="neutral"
          spark={perDay.length > 1 ? { values: perDay, label: t.spark.label, valueText: t.spark.today(perDay.at(-1) ?? 0), tone: "accent" } : undefined}
        />
        <StatTile label={t.figures.day} value={answer.active_day} />
        <StatTile label={t.figures.week} value={answer.active_week} />
        <StatTile label={t.figures.month} value={answer.active_month} />
        <StatTile label={t.figures.new} value={answer.new} />
        <StatTile label={t.figures.machines} value={answer.machines} upIs="neutral" />
        <StatTile label={t.figures.boards} value={answer.boards} upIs="neutral" />
      </div>
    </Reveal>

    <div class="charts">
      {#each charts(answer) as chart (chart.title)}
        <Reveal>
          <Card title={chart.title} emphasis="raised">
            <LineChart
              label={chart.title}
              labelHidden
              series={chart.series}
              points={chart.points}
              words={words(chart.legend)}
              summary={t.charts.summary(answer.installs, answer.days)}
              state={answer.installs === 0 ? "empty" : "ready"}
            />
          </Card>
        </Reveal>
      {/each}
    </div>

    <div class="grid">
      {#each [{ title: t.shares.builds, rows: answer.builds }, { title: t.shares.channels, rows: answer.channels }, { title: t.shares.platforms, rows: answer.platforms }, { title: t.shares.editions, rows: answer.editions.map((share) => ({ ...share, item: edition(share.item) })) }] as share (share.title)}
        <Reveal>
          <Card title={share.title} emphasis="raised">
            {#if share.rows.length > 0}
              <Donut parts={parts(share.rows)} label={share.title} total={t.shares.total(sum(share.rows))} size="small" />
            {:else}
              <p class="intro">{t.empty}</p>
            {/if}
          </Card>
        </Reveal>
      {/each}
      <Reveal>
        <Card title={t.tools.title} emphasis="raised">
          {#if answer.tools.length > 0}
            <BarChart bars={answer.tools.map((tool) => ({ label: tool.tool, value: tool.calls, valueText: `${number(tool.calls)} ${t.tools.calls}, ${number(tool.failed)} ${t.tools.failed}` }))} label={t.tools.title} colour="accent" />
          {:else}
            <p class="intro">{t.empty}</p>
          {/if}
        </Card>
      </Reveal>
      <Reveal>
        <Card title={t.errors.title} emphasis="raised">
          {#if answer.errors.length > 0}
            <BarChart bars={answer.errors.map((error) => ({ label: error.item, value: error.count, valueText: number(error.count) }))} label={t.errors.title} colour="series" />
          {:else}
            <p class="intro">{t.errors.none}</p>
          {/if}
        </Card>
      </Reveal>
    </div>

    <Reveal>
      <DataTable caption={t.table.caption} {columns} rows={answer.rows} rowKey={(row) => row.install} words={t.table.words} {chips} empty={nothing} />
    </Reveal>
  {/if}
</PageShell>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  .intro {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .range {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
  }

  .off {
    display: grid;
    justify-items: center;
    gap: var(--cl-space-s);
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(14ch, 100%), 1fr));
    gap: var(--cl-space-s);
  }

  .charts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(42ch, 100%), 1fr));
    gap: var(--cl-space-s);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(30ch, 100%), 1fr));
    gap: var(--cl-space-s);
  }
</style>
