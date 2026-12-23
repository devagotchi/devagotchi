<!-- ErrorsView: Cloud Admin's Service › Errors (observe_errors_get): how many errors and refusals, by code over time, each code and where it happened, and the newest errors with the request each one was (a customer's withheld unless the reader may open it), over the last hour, day or week, or one request id's. -->
<script lang="ts">
  import type { CodeCount, ErrorRow, ErrorsAnswer } from "../../../../../api/generated/observe.ts";
  import AreaChart from "#coldlight/primitives/AreaChart/AreaChart.svelte";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import DataTable from "#coldlight/primitives/DataTable/DataTable.svelte";
  import type { DataChip, DataColumn } from "#coldlight/primitives/DataTable/DataTable.variants.ts";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import StatTile from "#coldlight/primitives/StatTile/StatTile.svelte";
  import Table from "#coldlight/primitives/Table/Table.svelte";
  import type { TimePoint } from "#coldlight/primitives/TimeChart/TimeChart.variants.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content as t } from "./content.ts";
  import type { ErrorsState } from "./state.ts";

  interface Props {
    view: ErrorsState;
    hours: number;
    /** The request id searched for, if one is. */
    request?: string;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    onrange?: (hours: number) => void;
    /** Finds one request id's errors; none shows every error again. */
    onsearch?: (request: string | undefined) => void;
  }

  let { view, hours, request, nav, onrange, onsearch }: Props = $props();

  // What is typed in the search, starting from the request searched for.
  let typed = $derived(request ?? "");

  const number = (value: number) => value.toLocaleString("en");
  const formatTime = (at: Date) =>
    hours === 168 ? at.toLocaleString("en", { weekday: "short", hour: "2-digit", minute: "2-digit" }) : at.toLocaleTimeString("en", { hour: "2-digit", minute: "2-digit" });

  function points(answer: ErrorsAnswer): TimePoint[] {
    return answer.points.map((point) => ({
      at: new Date(point.at),
      values: Object.fromEntries(answer.series.map((code, index) => [code, point.counts[index] ?? 0])),
    }));
  }

  /** How many different codes: the same code in two domains is one code. */
  const distinct = (codes: CodeCount[]) => new Set(codes.map((code) => code.code)).size;

  const tone = (row: ErrorRow) => (row.status >= 500 ? "danger" : row.surface === "mcp" ? "warning" : "neutral");

  function find(event: SubmitEvent) {
    event.preventDefault();
    const id = typed.trim();
    onsearch?.(id === "" ? undefined : id);
  }

  const columns: Array<DataColumn<ErrorRow>> = [
    { key: "at", label: t.rows.columns.at, value: (row) => row.at, text: (row) => t.time(row.at), primary: true, search: false },
    { key: "code", label: t.rows.columns.code, value: (row) => row.code, render: code },
    { key: "where", label: t.rows.columns.where, value: (row) => row.place, text: (row) => `${t.rows.surfaces[row.surface] ?? row.surface}: ${row.place}` },
    { key: "domain", label: t.rows.columns.domain, value: (row) => row.domain },
    { key: "status", label: t.rows.columns.status, value: (row) => row.status, align: "end", search: false },
    { key: "request", label: t.rows.columns.request, value: (row) => row.request_id ?? "", render: requestCell, sort: false },
  ];

  const chips: Array<DataChip<ErrorRow>> = [
    { key: "failures", label: t.chips.failures, group: "kind", test: (row) => row.status >= 500 },
    { key: "refusals", label: t.chips.refusals, group: "kind", test: (row) => row.status < 500 && row.surface === "http" },
    { key: "tools", label: t.chips.tools, group: "kind", test: (row) => row.surface === "mcp" },
  ];
</script>

{#snippet range()}
  <div class="range" role="group" aria-label={t.range.label}>
    {#each t.ranges as each (each)}
      <Button emphasis={each === hours && !request ? "solid" : "outline"} tone={each === hours && !request ? "accent" : "neutral"} aria-pressed={each === hours && !request} onclick={() => onrange?.(each)}>{t.range.hours[each]}</Button>
    {/each}
  </div>
{/snippet}

{#snippet help()}
  <p class="help">{t.help}</p>
{/snippet}

{#snippet code(row: ErrorRow)}
  <Badge tone={tone(row)}>{row.code}</Badge>
{/snippet}

{#snippet requestCell(row: ErrorRow)}
  {#if row.request_id && row.opens}
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's own request page, its id in the query -->
    <a class="link" href="{t.paths.request}?id={encodeURIComponent(row.request_id)}" aria-label={t.rows.open(row.request_id)}><code class="code">{row.request_id}</code></a>
  {:else if row.request_id}
    <code class="code">{row.request_id}</code>
  {:else}
    <span class="note">{t.rows.withheld}</span>
  {/if}
{/snippet}

{#snippet none()}
  <p class="intro">{t.rows.none}</p>
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} action={range} helpLabel={t.how} {help}>
  <form class="search" onsubmit={find}>
    <div class="query"><Field label={t.search.label} hint={t.search.hint} type="search" bind:value={typed} width="fill" /></div>
    <div class="buttons">
      <Button type="submit" tone="accent">{t.search.find}</Button>
      {#if request}<Button emphasis="outline" onclick={() => onsearch?.(undefined)}>{t.search.clear}</Button>{/if}
    </div>
  </form>

  {#if view.kind === "loading"}
    <p class="intro" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone={view.error.code === "not_available" ? "info" : "danger"} title={t.refusals[view.error.code] ?? t.refusedTitle} live>{view.error.message}</Notice>
  {:else}
    {@const answer = view.answer}
    {#if answer.request}
      <p class="intro" role="status">{t.search.found(answer.request, answer.rows.length)}</p>
    {:else}
      <Reveal>
        <div class="figures">
          <StatTile label={t.figures.total} value={answer.total} upIs="bad" />
          <StatTile label={t.figures.failures} value={answer.failures} upIs="bad" />
          <StatTile label={t.figures.refusals} value={answer.total - answer.failures} upIs="bad" />
          <StatTile label={t.figures.codes} value={distinct(answer.codes)} upIs="neutral" />
        </div>
      </Reveal>
      <div class="charts">
        <Reveal>
          <Card title={t.chart.title} emphasis="raised">
            <AreaChart
              label={t.chart.title}
              labelHidden
              layout="stack"
              series={answer.series.map((series) => ({ key: series, label: series }))}
              points={points(answer)}
              words={{ table: t.chart.table, time: t.chart.time, legend: t.chart.legend, empty: t.chart.empty, loading: t.chart.loading }}
              summary={t.chart.summary(answer.total, distinct(answer.codes))}
              state={answer.total === 0 ? "empty" : "ready"}
              {formatTime}
              formatValue={number}
            />
          </Card>
        </Reveal>
        <Reveal>
          <Card title={t.codes.title} emphasis="raised">
            {#if answer.codes.length > 0}
              <Table
                caption={t.codes.caption}
                columns={[
                  { key: "code", label: t.codes.columns.code },
                  { key: "where", label: t.codes.columns.where },
                  { key: "count", label: t.codes.columns.count, align: "end" },
                ]}
                rows={answer.codes.slice(0, 12)}
                rowKey={(code) => `${code.code} ${code.domain} ${code.surface}`}
                density="compact"
              >
                {#snippet cell(code, key)}
                  {#if key === "code"}<code class="code">{code.code}</code>
                  {:else if key === "where"}{code.domain}
                  {:else}{number(code.count)}{/if}
                {/snippet}
              </Table>
            {:else}
              <p class="intro">{t.codes.none}</p>
            {/if}
          </Card>
        </Reveal>
      </div>
    {/if}
    <section class="part" aria-labelledby="rows">
      <h2 class="subtitle" id="rows">{t.rows.title}</h2>
      <DataTable caption={t.rows.caption} {columns} rows={answer.rows} rowKey={(row) => `${row.at} ${row.code} ${row.place} ${row.request_id ?? ""}`} words={t.table} {chips} empty={none} density="compact" pageSize={10} />
      {#if answer.withheld > 0}<p class="note">{t.rows.withheldNote(answer.withheld)}</p>{/if}
      <p class="note">{t.kept(answer.kept_days)}</p>
    </section>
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

  .subtitle {
    margin: 0;
    font: var(--cl-type-title);
  }

  .part {
    display: grid;
    gap: var(--cl-space-xs);
  }

  .range,
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
  }

  .search {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: end;
    max-inline-size: 80ch;
  }

  .query {
    flex: 1 1 32ch;
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(16ch, 100%), 1fr));
    gap: var(--cl-space-s);
  }

  .charts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(46ch, 100%), 1fr));
    gap: var(--cl-space-s);
  }

  .link {
    color: var(--cl-color-accent-fg);
  }

  .code {
    font: var(--cl-type-code);
    white-space: nowrap;
  }

</style>
