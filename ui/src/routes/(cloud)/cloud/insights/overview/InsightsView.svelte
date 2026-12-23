<!-- InsightsView: Cloud Admin's Activity on the service's real measurements (ops_insights_get), over 7, 30 or 90 days: visits (visitors and page views day by day, the pages most visited, devices, where visitors came from), sign-ups (accounts made day by day, the way in from an account made to a first board, which AI apps and sign-ins they joined with, who waits and who is active), and what the spaces used (calls and failures day by day, by plan and by tool, and each space's own for a role that may read customers). Every count is the engine's, held to the display rules there: one it withheld reads "fewer than 5" or "not shown", and the page says how many. -->
<script lang="ts">
  import type { InsightsAnswer, InsightsTenant } from "../../../../../api/generated/ops.ts";
  import Visual from "#coldlight/blocks/Visual/Visual.svelte";
  import BarChart from "#coldlight/primitives/BarChart/BarChart.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import DataTable from "#coldlight/primitives/DataTable/DataTable.svelte";
  import type { DataChip, DataColumn } from "#coldlight/primitives/DataTable/DataTable.variants.ts";
  import LineChart from "#coldlight/primitives/LineChart/LineChart.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import StatTile from "#coldlight/primitives/StatTile/StatTile.svelte";
  import type { TimeChartWords, TimePoint } from "#coldlight/primitives/TimeChart/TimeChart.variants.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { gateOf } from "../../../../../api/gate.ts";
  import { content as t } from "./content.ts";
  import { bar, duration, point, shown, text, withheldIn, type InsightsState } from "./state.ts";
  import type { Count } from "../../../../../api/generated/ops.ts";

  interface Props {
    view: InsightsState;
    days: number;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    onrange?: (days: number) => void;
  }

  let { view, days, nav, onrange }: Props = $props();

  const words = (legend: string): TimeChartWords => ({ table: t.chart.table, time: t.chart.time, legend, empty: t.chart.empty, loading: t.chart.loading });
  const at = (day: string) => new Date(`${day}T00:00:00Z`);

  /** A tile's value: the number, or why it is withheld. */
  const tile = (count: Count, smallest: number) => (shown(count) ? count : text(count, smallest));
  const sparkOf = (counts: Count[]) => counts.filter(shown);

  function bars(rows: Array<{ item: string; count: Count }>, smallest: number) {
    return rows.map((row) => ({ label: row.item, value: bar(row.count), valueText: text(row.count, smallest) }));
  }

  function funnel(answer: InsightsAnswer) {
    return answer.sign_ups.steps.map((step) => ({ label: t.funnel.steps[step.step] ?? step.step, value: bar(step.count), valueText: text(step.count, answer.smallest) }));
  }

  function visitsDaily(answer: InsightsAnswer): TimePoint[] {
    return answer.visits.daily.map((day) => ({ at: at(day.day), values: { visitors: point(day.visitors), views: point(day.views) } }));
  }

  function madeDaily(answer: InsightsAnswer): TimePoint[] {
    return answer.sign_ups.daily.map((day) => ({ at: at(day.day), values: { made: point(day.count) } }));
  }

  function callsDaily(answer: InsightsAnswer): TimePoint[] {
    return answer.usage.daily.map((day) => ({ at: at(day.day), values: { calls: point(day.calls.calls), failures: point(day.calls.failures) } }));
  }

  const callRows = (answer: InsightsAnswer, rows: InsightsAnswer["usage"]["plans"], none = "") =>
    rows.map((row) => ({
      label: row.item || none,
      value: bar(row.calls.calls),
      valueText: shown(row.calls.calls) ? t.callsText(text(row.calls.calls, answer.smallest), text(row.calls.failures, answer.smallest)) : text(row.calls.calls, answer.smallest),
    }));

  const columns: Array<DataColumn<InsightsTenant>> = [
    { key: "tenant", label: t.tenants.columns.tenant, value: (row) => row.tenant, text: (row) => t.space(row.tenant), primary: true },
    { key: "plan", label: t.tenants.columns.plan, value: (row) => row.plan, text: (row) => row.plan || t.plans.none },
    { key: "calls", label: t.tenants.columns.calls, value: (row) => row.calls, text: (row) => row.calls.toLocaleString(), align: "end", search: false },
    { key: "failures", label: t.tenants.columns.failures, value: (row) => row.failures, text: (row) => row.failures.toLocaleString(), align: "end", search: false },
    { key: "ms", label: t.tenants.columns.time, value: (row) => row.ms, text: (row) => duration(row.ms), align: "end", search: false },
    { key: "tools", label: t.tenants.columns.tools, value: (row) => row.top_tools.join(", ") },
    { key: "last", label: t.tenants.columns.last, value: (row) => row.last_day ?? "", text: (row) => (row.last_day ? t.day(row.last_day) : "—"), search: false },
  ];

  const chips: Array<DataChip<InsightsTenant>> = [
    { key: "calling", label: t.tenants.chips.calling, group: "activity", test: (row) => row.calls > 0 },
    { key: "idle", label: t.tenants.chips.idle, group: "activity", test: (row) => row.calls === 0 },
    { key: "failing", label: t.tenants.chips.failing, test: (row) => row.failures > 0 },
  ];
</script>

{#snippet range()}
  <div class="range" role="group" aria-label={t.range.label}>
    {#each t.ranges as each (each)}
      <Button emphasis={each === days ? "solid" : "outline"} tone={each === days ? "accent" : "neutral"} aria-pressed={each === days} onclick={() => onrange?.(each)}>{t.range.days(each)}</Button>
    {/each}
  </div>
{/snippet}

{#snippet help()}
  {#each t.help as line, index (index)}<p class="help">{line}</p>{/each}
  {#if view.kind === "shown" && view.answer.on}
    <p class="help">
      {t.kept(view.answer.retention_days)}
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's settings page, served by the engine -->
      <a href={t.settings.href} rel="external">{t.settings.label}</a>
    </p>
  {/if}
{/snippet}

{#snippet nothing()}
  <p class="intro">{t.tenants.empty}</p>
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} action={range} helpLabel={t.how} {help}>
  {#if view.kind === "loading"}
    <p class="intro" role="status">{t.loading}</p>
  {:else if view.kind === "refused" && gateOf(view.error)}
    <!-- Not on for this hub (a gate the engine keeps): said plainly, in the engine's words. -->
    <div class="off">
      <Visual kind="empty" size="large" />
      <Notice tone="info" title={t.refusals[view.error.code] ?? t.refusedTitle}>{view.error.message}</Notice>
    </div>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={t.refusals[view.error.code] ?? t.refusedTitle} live>{view.error.message}</Notice>
  {:else if !view.answer.on}
    <div class="off">
      <Visual kind="empty" size="large" />
      <Notice tone="info" title={t.off.title}>
        {t.off.body}
        {#snippet next()}
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's settings page, served by the engine -->
          <a href={t.settings.href} rel="external">{t.settings.label}</a>
        {/snippet}
      </Notice>
    </div>
  {:else}
    {@const answer = view.answer}
    {@const k = answer.smallest}
    {@const held = withheldIn(answer)}
    {@const visitors = answer.visits.daily.map((day) => day.visitors)}
    {@const views = answer.visits.daily.map((day) => day.views)}
    {@const made = answer.sign_ups.daily.map((day) => day.count)}
    {@const calls = answer.usage.daily.map((day) => day.calls.calls)}
    <p class="since">{t.since(answer.since, answer.days)}</p>
    {#if held > 0}
      <Notice tone="info" title={t.suppressed.title(held)}>{t.suppressed.body(k)}</Notice>
    {/if}

    <section class="part" aria-labelledby="visits">
      <h2 id="visits" class="part-title">{t.sections.visits}</h2>
      <Reveal>
        <div class="figures">
          <StatTile
            label={t.figures.visitors}
            value={tile(answer.visits.visitors, k)}
            upIs="good"
            spark={sparkOf(visitors).length > 1 ? { values: sparkOf(visitors), label: t.daily.visitors, valueText: text(answer.visits.visitors, k), tone: "accent" } : undefined}
          />
          <StatTile
            label={t.figures.views}
            value={tile(answer.visits.views, k)}
            upIs="neutral"
            spark={sparkOf(views).length > 1 ? { values: sparkOf(views), label: t.daily.views, valueText: text(answer.visits.views, k) } : undefined}
          />
        </div>
      </Reveal>
      <div class="charts">
        <Reveal>
          <Card title={t.daily.title} emphasis="raised">
            <LineChart
              label={t.daily.title}
              labelHidden
              series={[
                { key: "visitors", label: t.daily.visitors },
                { key: "views", label: t.daily.views },
              ]}
              points={visitsDaily(answer)}
              words={words(t.daily.legend)}
              summary={t.daily.summary(text(answer.visits.visitors, k), answer.days)}
              formatValue={(n) => n.toLocaleString()}
              state={answer.visits.daily.every((day) => day.visitors === 0) ? "empty" : "ready"}
            />
          </Card>
        </Reveal>
        <Reveal>
          <Card title={t.pages.title} emphasis="raised">
            {#if answer.visits.pages.length > 0}
              <BarChart bars={answer.visits.pages.map((page) => ({ label: page.item, value: bar(page.views), valueText: text(page.views, k) }))} label={t.pages.title} colour="accent" />
            {:else}
              <p class="intro">{t.empty}</p>
            {/if}
          </Card>
        </Reveal>
      </div>
      <div class="grid">
        <Reveal>
          <Card title={t.devices.title} emphasis="raised">
            {#if answer.visits.devices.length > 0}
              <BarChart bars={bars(answer.visits.devices.map((row) => ({ item: row.item, count: row.visitors })), k)} label={t.devices.title} />
            {:else}
              <p class="intro">{t.empty}</p>
            {/if}
          </Card>
        </Reveal>
        <Reveal>
          <Card title={t.sources.title} emphasis="raised">
            {#if answer.visits.referrers.length + answer.visits.campaigns.length === 0}
              <p class="intro">{t.sources.none}</p>
            {:else}
              <ul class="sources">
                {#each answer.visits.referrers as row (row.item)}
                  <li><span class="kind">{t.sources.referrer}</span><span class="item">{row.item}</span><span class="n">{text(row.views, k)}</span></li>
                {/each}
                {#each answer.visits.campaigns as row (row.item)}
                  <li><span class="kind">{t.sources.campaign}</span><span class="item">{row.item}</span><span class="n">{text(row.views, k)}</span></li>
                {/each}
              </ul>
            {/if}
          </Card>
        </Reveal>
      </div>
    </section>

    <section class="part" aria-labelledby="sign-ups">
      <h2 id="sign-ups" class="part-title">{t.sections.signUps}</h2>
      <Reveal>
        <div class="figures">
          <StatTile
            label={t.figures.made}
            value={tile(answer.sign_ups.steps[0]?.count ?? 0, k)}
            spark={sparkOf(made).length > 1 ? { values: sparkOf(made), label: t.madeDaily.made, valueText: text(answer.sign_ups.steps[0]?.count ?? 0, k), tone: "accent" } : undefined}
          />
          <StatTile label={t.figures.week} value={tile(answer.sign_ups.active_week, k)} />
          <StatTile label={t.figures.month} value={tile(answer.sign_ups.active_month, k)} />
          <StatTile label={t.figures.waiting} value={tile(answer.sign_ups.waiting, k)} upIs="neutral" />
        </div>
      </Reveal>
      <div class="charts">
        <Reveal>
          <Card title={t.funnel.title} description={t.funnel.about} emphasis="raised">
            <BarChart bars={funnel(answer)} label={t.funnel.title} colour="accent" />
          </Card>
        </Reveal>
        <Reveal>
          <Card title={t.madeDaily.title} emphasis="raised">
            <LineChart
              label={t.madeDaily.title}
              labelHidden
              series={[{ key: "made", label: t.madeDaily.made }]}
              points={madeDaily(answer)}
              words={words(t.madeDaily.legend)}
              summary={t.madeDaily.summary(text(answer.sign_ups.steps[0]?.count ?? 0, k), answer.days)}
              state={answer.sign_ups.daily.every((day) => day.count === 0) ? "empty" : "ready"}
            />
          </Card>
        </Reveal>
      </div>
      <div class="grid">
        <Reveal>
          <Card title={t.clients.title} emphasis="raised">
            {#if answer.sign_ups.clients.length > 0}
              <BarChart bars={bars(answer.sign_ups.clients, k)} label={t.clients.title} />
            {:else}
              <p class="intro">{t.empty}</p>
            {/if}
          </Card>
        </Reveal>
        <Reveal>
          <Card title={t.signIns.title} emphasis="raised">
            {#if answer.sign_ups.sign_ins.length > 0}
              <BarChart bars={bars(answer.sign_ups.sign_ins, k)} label={t.signIns.title} />
            {:else}
              <p class="intro">{t.empty}</p>
            {/if}
          </Card>
        </Reveal>
      </div>
    </section>

    <section class="part" aria-labelledby="usage">
      <h2 id="usage" class="part-title">{t.sections.usage}</h2>
      {#if !answer.usage.metered}
        <Notice tone="info" title={t.unmetered} />
      {/if}
      <Reveal>
        <div class="figures">
          <StatTile label={t.figures.tenants} value={tile(answer.usage.total.tenants, k)} />
          <StatTile
            label={t.figures.calls}
            value={tile(answer.usage.total.calls, k)}
            spark={sparkOf(calls).length > 1 ? { values: sparkOf(calls), label: t.callsDaily.calls, valueText: text(answer.usage.total.calls, k), tone: "accent" } : undefined}
          />
          <StatTile label={t.figures.failures} value={tile(answer.usage.total.failures, k)} upIs="bad" />
          <StatTile label={t.figures.time} value={shown(answer.usage.total.ms) ? duration(answer.usage.total.ms) : text(answer.usage.total.ms, k)} upIs="neutral" />
        </div>
      </Reveal>
      <div class="charts">
        <Reveal>
          <Card title={t.callsDaily.title} emphasis="raised">
            <LineChart
              label={t.callsDaily.title}
              labelHidden
              series={[
                { key: "calls", label: t.callsDaily.calls },
                { key: "failures", label: t.callsDaily.failures },
              ]}
              points={callsDaily(answer)}
              words={words(t.callsDaily.legend)}
              summary={t.callsDaily.summary(text(answer.usage.total.calls, k), answer.days)}
              state={answer.usage.daily.every((day) => day.calls.calls === 0) ? "empty" : "ready"}
            />
          </Card>
        </Reveal>
        <Reveal>
          <Card title={t.plans.title} emphasis="raised">
            {#if answer.usage.plans.length > 0}
              <BarChart bars={callRows(answer, answer.usage.plans, t.plans.none)} label={t.plans.title} />
            {:else}
              <p class="intro">{t.empty}</p>
            {/if}
          </Card>
        </Reveal>
      </div>
      <!-- The tools on a row of their own, so their names have the room. -->
      <Reveal>
        <Card title={t.tools.title} emphasis="raised">
          {#if answer.usage.tools.length > 0}
            <BarChart bars={callRows(answer, answer.usage.tools)} label={t.tools.title} colour="accent" />
          {:else}
            <p class="intro">{t.empty}</p>
          {/if}
        </Card>
      </Reveal>
      {#if answer.usage.tenants}
        <Reveal>
          <DataTable caption={t.tenants.caption} {columns} rows={answer.usage.tenants} rowKey={(row) => row.tenant} words={t.tenants.words} {chips} empty={nothing} />
        </Reveal>
      {:else}
        <Notice tone="info" title={t.tenants.hidden.title}>{t.tenants.hidden.body}</Notice>
      {/if}
    </section>
  {/if}
</PageShell>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  .intro,
  .since {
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

  .part {
    display: grid;
    gap: var(--cl-space-s);
  }

  .part-title {
    margin: var(--cl-space-xs) 0 0;
    font: var(--cl-type-heading);
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(16ch, 100%), 1fr));
    gap: var(--cl-space-s);
  }

  .charts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(42ch, 100%), 1fr));
    gap: var(--cl-space-s);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(32ch, 100%), 1fr));
    gap: var(--cl-space-s);
  }

  .sources {
    display: grid;
    gap: var(--cl-space-2xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .sources li {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    gap: var(--cl-space-xs);
    align-items: baseline;
  }

  .kind,
  .n {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .item {
    overflow-wrap: anywhere;
  }
</style>
