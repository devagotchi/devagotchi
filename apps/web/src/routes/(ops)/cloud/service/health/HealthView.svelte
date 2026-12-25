<!-- HealthView: Cloud Admin's Service › Health (observe_health_get): the headline figures, the service's promises with the room left for failure, requests and failures and how long they took over the range, each route and AI tool, the database, outside services and the hub's processes, over the last hour, day or week. -->
<script lang="ts">
  import type { HealthAnswer, Objective, OutsideHealth, RouteHealth, TableHealth, ToolHealth } from "../../../../../api/generated/observe.ts";
  import Visual from "#coldlight/blocks/Visual/Visual.svelte";
  import AreaChart from "#coldlight/primitives/AreaChart/AreaChart.svelte";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import DataTable from "#coldlight/primitives/DataTable/DataTable.svelte";
  import type { DataColumn } from "#coldlight/primitives/DataTable/DataTable.variants.ts";
  import Disclosure from "#coldlight/primitives/Disclosure/Disclosure.svelte";
  import LineChart from "#coldlight/primitives/LineChart/LineChart.svelte";
  import Meter from "#coldlight/primitives/Meter/Meter.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import StatTile from "#coldlight/primitives/StatTile/StatTile.svelte";
  import type { TimeChartWords, TimePoint } from "#coldlight/primitives/TimeChart/TimeChart.variants.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content as t } from "./content.ts";
  import type { HealthState } from "./state.ts";

  interface Props {
    view: HealthState;
    hours: number;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    onrange?: (hours: number) => void;
  }

  let { view, hours, nav, onrange }: Props = $props();

  type Tone = "neutral" | "accent" | "success" | "warning" | "pending" | "danger";
  const tones: Record<string, Tone> = { met: "success", at_risk: "warning", missed: "danger", too_few: "neutral", not_measured: "pending" };
  const words = (legend: string): TimeChartWords => ({ table: t.charts.table, time: t.charts.time, legend, empty: t.charts.empty, loading: t.charts.loading });
  const time = (at: string) => new Date(at);
  const formatTime = (at: Date) =>
    hours === 168 ? at.toLocaleString("en", { weekday: "short", hour: "2-digit", minute: "2-digit" }) : at.toLocaleTimeString("en", { hour: "2-digit", minute: "2-digit" });
  const number = (value: number) => value.toLocaleString("en");
  const ms = (value: number) => t.ms(value);

  function traffic(answer: HealthAnswer): TimePoint[] {
    return answer.timeline.map((point) => ({
      at: time(point.at),
      values: { ok: point.requests - point.errors - point.refused, refused: point.refused, errors: point.errors },
    }));
  }

  function latency(answer: HealthAnswer): TimePoint[] {
    return answer.timeline.map((point) => ({ at: time(point.at), values: { p50: point.p50_ms, p95: point.p95_ms } }));
  }

  function tools(answer: HealthAnswer): TimePoint[] {
    return answer.timeline.map((point) => ({ at: time(point.at), values: { calls: point.tool_calls, errors: point.tool_errors } }));
  }

  function levelPoints(points: Array<{ at: string; value: number | null }>, scale = 1): TimePoint[] {
    return points.map((point) => ({ at: time(point.at), values: { value: point.value === null ? null : point.value / scale } }));
  }

  const routeColumns: Array<DataColumn<RouteHealth>> = [
    { key: "route", label: t.routes.columns.route, value: (row) => `${row.method} ${row.route}`, text: (row) => `${row.method} ${row.route === "none" ? t.routes.unmatched : row.route}`, primary: true },
    { key: "requests", label: t.routes.columns.requests, value: (row) => row.traffic.requests, text: (row) => number(row.traffic.requests), align: "end", search: false },
    { key: "failed", label: t.routes.columns.failed, value: (row) => row.traffic.errors, align: "end", search: false },
    { key: "refused", label: t.routes.columns.refused, value: (row) => row.traffic.refused, align: "end", search: false },
    { key: "p50", label: t.routes.columns.p50, value: (row) => row.traffic.p50_ms ?? 0, text: (row) => t.ms(row.traffic.p50_ms), align: "end", search: false },
    { key: "p95", label: t.routes.columns.p95, value: (row) => row.traffic.p95_ms ?? 0, text: (row) => t.ms(row.traffic.p95_ms), align: "end", search: false },
    { key: "p99", label: t.routes.columns.p99, value: (row) => row.traffic.p99_ms ?? 0, text: (row) => t.ms(row.traffic.p99_ms), align: "end", search: false },
  ];

  const toolColumns: Array<DataColumn<ToolHealth>> = [
    { key: "tool", label: t.tools.columns.tool, value: (row) => row.tool, primary: true },
    { key: "via", label: t.tools.columns.via, value: (row) => row.via, text: (row) => t.tools.via[row.via] ?? row.via },
    { key: "calls", label: t.tools.columns.calls, value: (row) => row.calls, text: (row) => number(row.calls), align: "end", search: false },
    { key: "errors", label: t.tools.columns.errors, value: (row) => row.errors, align: "end", search: false },
    { key: "p50", label: t.tools.columns.p50, value: (row) => row.p50_ms ?? 0, text: (row) => t.ms(row.p50_ms), align: "end", search: false },
    { key: "p95", label: t.tools.columns.p95, value: (row) => row.p95_ms ?? 0, text: (row) => t.ms(row.p95_ms), align: "end", search: false },
    { key: "p99", label: t.tools.columns.p99, value: (row) => row.p99_ms ?? 0, text: (row) => t.ms(row.p99_ms), align: "end", search: false },
  ];

  const tableColumns: Array<DataColumn<TableHealth>> = [
    { key: "table", label: t.database.tables.columns.table, value: (row) => row.table, text: (row) => (row.table === "none" ? t.database.tables.none : row.table), primary: true },
    { key: "operation", label: t.database.tables.columns.operation, value: (row) => row.operation },
    { key: "queries", label: t.database.tables.columns.queries, value: (row) => row.queries, text: (row) => number(row.queries), align: "end", search: false },
    { key: "p95", label: t.database.tables.columns.p95, value: (row) => row.p95_ms ?? 0, text: (row) => t.ms(row.p95_ms), align: "end", search: false },
    { key: "total", label: t.database.tables.columns.total, value: (row) => row.total_ms, text: (row) => t.ms(row.total_ms), align: "end", search: false },
  ];

  const outsideColumns: Array<DataColumn<OutsideHealth>> = [
    { key: "host", label: t.outside.columns.host, value: (row) => row.host, primary: true },
    { key: "calls", label: t.outside.columns.calls, value: (row) => row.calls, align: "end", search: false },
    { key: "errors", label: t.outside.columns.errors, value: (row) => row.errors, align: "end", search: false },
    { key: "p50", label: t.outside.columns.p50, value: (row) => row.p50_ms ?? 0, text: (row) => t.ms(row.p50_ms), align: "end", search: false },
    { key: "p95", label: t.outside.columns.p95, value: (row) => row.p95_ms ?? 0, text: (row) => t.ms(row.p95_ms), align: "end", search: false },
  ];

  const left = (objective: Objective) => Math.max(0, Math.min(1, objective.budget_left ?? 0));
</script>

{#snippet range()}
  <div class="range" role="group" aria-label={t.range.label}>
    {#each t.ranges as each (each)}
      <Button emphasis={each === hours ? "solid" : "outline"} tone={each === hours ? "accent" : "neutral"} aria-pressed={each === hours} onclick={() => onrange?.(each)}>{t.range.hours[each]}</Button>
    {/each}
  </div>
{/snippet}

{#snippet help()}
  <p class="help">{t.help}</p>
{/snippet}

{#snippet nothing(words: string)}
  <p class="intro">{words}</p>
{/snippet}

{#snippet noRoutes()}{@render nothing(t.routes.none)}{/snippet}
{#snippet noTools()}{@render nothing(t.tools.none)}{/snippet}
{#snippet noTables()}{@render nothing(t.database.none)}{/snippet}
{#snippet noOutside()}{@render nothing(t.outside.none)}{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} action={range} helpLabel={t.how} {help}>
  {#if view.kind === "loading"}
    <p class="intro" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone={view.error.code === "not_available" ? "info" : "danger"} title={t.refusals[view.error.code] ?? t.refusedTitle} live>{view.error.message}</Notice>
  {:else}
    {@const answer = view.answer}
    {@const requests = answer.requests}
    {@const calls = answer.tools.reduce((sum, tool) => sum + tool.calls, 0)}
    {@const failedCalls = answer.tools.reduce((sum, tool) => sum + tool.errors, 0)}
    {@const measured = answer.since !== null}
    {#if !measured}
      <div class="nothing">
        <Visual kind="empty" size="large" />
        <Notice tone="info" title={t.empty.title}>{t.empty.body}</Notice>
      </div>
    {:else}
      <Reveal>
        <div class="figures">
          <StatTile
            label={t.figures.requests}
            value={requests.requests}
            upIs="neutral"
            spark={answer.timeline.length > 1 ? { values: answer.timeline.map((point) => point.requests), label: t.spark.requests, valueText: t.figures.perMinute(requests.per_minute ?? 0), tone: "accent" } : undefined}
          />
          <StatTile label={t.figures.errorRate} value={requests.errors} upIs="bad" />
          <StatTile label={t.figures.refused} value={requests.refused} upIs="bad" />
          <StatTile
            label={t.figures.p95}
            value={t.ms(requests.p95_ms)}
            upIs="bad"
            spark={answer.timeline.length > 1 ? { values: answer.timeline.map((point) => point.p95_ms ?? 0), label: t.spark.latency, valueText: t.ms(requests.p95_ms) } : undefined}
          />
          <StatTile label={t.figures.toolCalls} value={calls} upIs="neutral" />
          <StatTile label={t.figures.queries} value={t.ms(answer.database.p95_ms)} upIs="bad" />
        </div>
      </Reveal>
    {/if}

    <section class="part" aria-labelledby="objectives">
      <h2 class="subtitle" id="objectives">{t.objectives.title}</h2>
      <p class="intro">{t.objectives.intro}</p>
      <div class="objectives">
        {#each answer.objectives as objective (objective.id)}
          <Card title={objective.name} emphasis="raised" headingLevel={3}>
            {#snippet actions()}
              <Badge tone={tones[objective.state] ?? "neutral"}>{t.objectives.states[objective.state] ?? objective.state}</Badge>
            {/snippet}
            <p class="target">{t.objectives.target(objective.target ?? 0, objective.good_is, objective.days)}</p>
            {#if objective.state === "too_few"}
              <p class="note">{t.objectives.tooFew(objective.target ?? 0.99, objective.good, objective.total)}</p>
            {:else if objective.state !== "not_measured"}
              <Meter
                label={t.objectives.budget}
                value={left(objective) * 100}
                max={100}
                valueText={t.objectives.budgetText(objective.budget_left)}
                tone={objective.state === "missed" || objective.state === "at_risk" ? "warning" : "accent"}
              />
              <p class="note">{t.objectives.kept(objective.good, objective.total)}{objective.achieved !== null ? ` (${t.share(objective.achieved)})` : ""}</p>
              <p class="note">{t.objectives.burn(objective.burn_hour)}</p>
            {/if}
            <p class="note">{objective.note}</p>
          </Card>
        {/each}
      </div>
      <p class="note">{t.objectives.alerts}</p>
    </section>

    {#if measured}
      <div class="charts">
        <Reveal>
          <Card title={t.charts.traffic.title} emphasis="raised">
            <AreaChart
              label={t.charts.traffic.title}
              labelHidden
              layout="stack"
              series={[
                { key: "ok", label: t.charts.traffic.ok },
                { key: "refused", label: t.charts.traffic.refused },
                { key: "errors", label: t.charts.traffic.errors },
              ]}
              points={traffic(answer)}
              words={words(t.charts.traffic.legend)}
              summary={t.charts.summary(requests.requests, answer.hours)}
              {formatTime}
              formatValue={number}
            />
          </Card>
        </Reveal>
        <Reveal>
          <Card title={t.charts.latency.title} emphasis="raised">
            <LineChart
              label={t.charts.latency.title}
              labelHidden
              series={[
                { key: "p50", label: t.charts.latency.p50 },
                { key: "p95", label: t.charts.latency.p95 },
              ]}
              points={latency(answer)}
              words={words(t.charts.latency.legend)}
              summary={`${t.figures.p95} ${t.ms(requests.p95_ms)}`}
              {formatTime}
              formatValue={ms}
            />
          </Card>
        </Reveal>
        {#if calls > 0}
          <Reveal>
            <Card title={t.charts.tools.title} emphasis="raised">
              <AreaChart
                label={t.charts.tools.title}
                labelHidden
                series={[
                  { key: "calls", label: t.charts.tools.calls },
                  { key: "errors", label: t.charts.tools.errors },
                ]}
                points={tools(answer)}
                words={words(t.charts.tools.legend)}
                summary={t.charts.tools.summary(calls, t.figures.toolErrors(failedCalls))}
                {formatTime}
                formatValue={number}
              />
            </Card>
          </Reveal>
        {/if}
      </div>

      <section class="part" aria-labelledby="routes">
        <h2 class="subtitle" id="routes">{t.routes.title}</h2>
        {#if answer.routes.length === 0}{@render noRoutes()}{:else}
          <DataTable caption={t.routes.caption} columns={routeColumns} rows={answer.routes} rowKey={(row) => `${row.method} ${row.route}`} words={t.table("routes")} empty={noRoutes} density="compact" pageSize={10} />
        {/if}
      </section>

      <section class="part" aria-labelledby="tools">
        <h2 class="subtitle" id="tools">{t.tools.title}</h2>
        {#if answer.tools.length === 0}{@render noTools()}{:else}
          <DataTable caption={t.tools.caption} columns={toolColumns} rows={answer.tools} rowKey={(row) => `${row.tool} ${row.via}`} words={t.table("tools")} empty={noTools} density="compact" pageSize={10} />
        {/if}
      </section>

      <div class="grid">
        <Card title={t.database.title} emphasis="raised">
          <div class="small-figures">
            <StatTile size="compact" label={t.database.queries} value={answer.database.queries} upIs="neutral" />
            <StatTile size="compact" label={t.database.pool} value={t.database.poolText(answer.database.pool_used, answer.database.pool_idle)} upIs="neutral" />
            <StatTile size="compact" label={t.database.wait} value={t.ms(answer.database.wait_p95_ms)} upIs="bad" />
            <StatTile size="compact" label={t.database.retries} value={t.database.retriesText(answer.database.retried, answer.database.gave_up)} upIs="bad" />
          </div>
        </Card>
        <Card title={t.process.title} emphasis="raised" description={t.process.processes(answer.process.processes)}>
          <div class="small-figures">
            <StatTile size="compact" label={t.process.memory} value={t.bytes(answer.process.memory_bytes)} upIs="neutral" />
            <StatTile size="compact" label={t.process.cpu} value={t.process.cpuText(answer.process.cpu_percent)} upIs="neutral" />
            <StatTile size="compact" label={t.process.files} value={t.process.count(answer.process.open_files)} upIs="neutral" />
            <StatTile size="compact" label={t.process.threads} value={t.process.count(answer.process.threads)} upIs="neutral" />
            <StatTile size="compact" label={t.process.tasks} value={t.process.count(answer.process.tasks)} upIs="neutral" />
          </div>
          {#if !answer.process.platform}
            <p class="note">{t.process.notHere}</p>
          {:else if answer.process.memory.some((point) => point.value !== null)}
            <LineChart
              label={t.charts.memory.title}
              series={[{ key: "value", label: t.charts.memory.legend }]}
              points={levelPoints(answer.process.memory, 1024 * 1024)}
              words={words(t.charts.memory.legend)}
              summary={`${t.process.memory} ${t.bytes(answer.process.memory_bytes)}`}
              {formatTime}
              formatValue={(value) => `${number(Math.round(value))} MiB`}
              size="compact"
            />
          {/if}
        </Card>
      </div>

      <section class="part" aria-labelledby="tables">
        <h2 class="subtitle" id="tables">{t.database.tables.title}</h2>
        {#if answer.database.tables.length === 0}{@render noTables()}{:else}
          <DataTable caption={t.database.tables.caption} columns={tableColumns} rows={answer.database.tables} rowKey={(row) => `${row.operation} ${row.table}`} words={t.table("tables")} empty={noTables} density="compact" pageSize={10} />
        {/if}
      </section>

      <section class="part" aria-labelledby="outside">
        <h2 class="subtitle" id="outside">{t.outside.title}</h2>
        {#if answer.outside.length === 0}{@render noOutside()}{:else}
          <DataTable caption={t.outside.caption} columns={outsideColumns} rows={answer.outside} rowKey={(row) => row.host} words={t.table("hosts")} empty={noOutside} density="compact" pageSize={10} />
        {/if}
      </section>
    {/if}

    {#if answer.dropped.minutes + answer.dropped.errors + answer.dropped.traces > 0}
      <Notice tone="warning" title={t.dropped(answer.dropped.minutes, answer.dropped.errors, answer.dropped.traces)} />
    {/if}

    <Disclosure label={t.technical.label} detail={t.build(answer.build, answer.channel)} surface="edged">
      <p class="note">{t.technical.body}</p>
    </Disclosure>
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

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .target {
    margin: 0;
    font: var(--cl-type-body);
  }

  .subtitle {
    margin: 0;
    font: var(--cl-type-title);
  }

  .part {
    display: grid;
    gap: var(--cl-space-xs);
  }

  .range {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
  }

  .nothing {
    display: grid;
    justify-items: center;
    gap: var(--cl-space-s);
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(16ch, 100%), 1fr));
    gap: var(--cl-space-s);
  }

  .small-figures {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(14ch, 100%), 1fr));
    gap: var(--cl-space-xs);
  }

  .objectives {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(32ch, 100%), 1fr));
    gap: var(--cl-space-s);
  }

  .charts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(46ch, 100%), 1fr));
    gap: var(--cl-space-s);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(40ch, 100%), 1fr));
    gap: var(--cl-space-s);
  }
</style>
