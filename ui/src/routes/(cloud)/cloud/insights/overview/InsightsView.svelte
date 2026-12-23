<!-- InsightsView: Cloud Admin's Activity, every chart at once (ops_insights_get): the four figures that matter, visitors day by day, the way in from a visit to a first command, which AI apps and sign-ins people joined with, devices, the pages most visited and where visitors came from, over 7, 30 or 90 days. -->
<script lang="ts">
  import type { InsightsAnswer } from "../../../../../api/generated/ops.ts";
  import Visual from "#coldlight/blocks/Visual/Visual.svelte";
  import BarChart from "#coldlight/primitives/BarChart/BarChart.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import CountUp from "#coldlight/primitives/CountUp/CountUp.svelte";
  import Donut from "#coldlight/primitives/Donut/Donut.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import Sparkline from "#coldlight/primitives/Sparkline/Sparkline.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { gateOf } from "../../../../../api/gate.ts";
  import { content as t } from "./content.ts";
  import type { InsightsState } from "./state.ts";

  interface Props {
    view: InsightsState;
    days: number;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    onrange?: (days: number) => void;
  }

  let { view, days, nav, onrange }: Props = $props();

  const parts = (rows: Array<{ item: string; count: number }>) => rows.map((row) => ({ label: row.item, value: row.count, valueText: String(row.count) }));
  const sum = (rows: Array<{ count: number }>) => rows.reduce((total, row) => total + row.count, 0);

  function funnel(answer: InsightsAnswer) {
    const steps = t.funnel.steps;
    return (Object.keys(steps) as Array<keyof typeof steps>).map((step) => ({
      label: steps[step],
      value: answer.funnel[step],
      valueText: String(answer.funnel[step]),
    }));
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
  {#if view.kind === "shown" && view.answer.on}
    <p class="help">
      {t.kept(view.answer.retention_days)}
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's settings page, served by the engine -->
      <a href={t.settings.href} rel="external">{t.settings.label}</a>
    </p>
  {/if}
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} action={range} helpLabel={t.how} {help}>

  {#if view.kind === "loading"}
    <p class="intro">{t.loading}</p>
  {:else if view.kind === "refused" && gateOf(view.error)}
    <!-- Not on for this hub yet (a flag the engine keeps): said plainly, in the engine's words. -->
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
    <Reveal>
      <ul class="figures">
        <li class="figure"><CountUp value={answer.funnel.visitors} size="hero" /><span class="label">{t.figures.visitors}</span></li>
        <li class="figure"><CountUp value={answer.funnel.made} size="hero" /><span class="label">{t.figures.made}</span></li>
        <li class="figure"><CountUp value={answer.active_week} size="hero" /><span class="label">{t.figures.week}</span></li>
        <li class="figure"><CountUp value={answer.waiting} size="hero" /><span class="label">{t.figures.waiting}</span></li>
      </ul>
    </Reveal>

    <div class="grid">
      <Reveal>
        <Card title={t.daily.title} emphasis="raised">
          {#if answer.daily.length > 0}
            <Sparkline values={answer.daily.map((day) => day.visitors)} label={t.daily.spark} valueText={t.daily.line(answer.funnel.visitors, answer.days)} tone="accent" />
          {:else}
            <p class="intro">{t.empty}</p>
          {/if}
        </Card>
      </Reveal>
      <Reveal>
        <Card title={t.funnel.title} emphasis="raised">
          <BarChart bars={funnel(answer)} label={t.funnel.title} colour="series" />
        </Card>
      </Reveal>
      <Reveal>
        <Card title={t.clients.title} emphasis="raised">
          {#if answer.clients.length > 0}
            <Donut parts={parts(answer.clients)} label={t.clients.title} total={t.clients.total(sum(answer.clients))} />
          {:else}
            <p class="intro">{t.empty}</p>
          {/if}
        </Card>
      </Reveal>
      <Reveal>
        <Card title={t.signIns.title} emphasis="raised">
          {#if answer.sign_ins.length > 0}
            <Donut parts={parts(answer.sign_ins)} label={t.signIns.title} total={t.signIns.total(sum(answer.sign_ins))} />
          {:else}
            <p class="intro">{t.empty}</p>
          {/if}
        </Card>
      </Reveal>
      <Reveal>
        <Card title={t.pages.title} emphasis="raised">
          {#if answer.pages.length > 0}
            <BarChart bars={answer.pages.map((page) => ({ label: page.item, value: page.views, valueText: String(page.views) }))} label={t.pages.title} colour="accent" />
          {:else}
            <p class="intro">{t.empty}</p>
          {/if}
        </Card>
      </Reveal>
      <Reveal>
        <Card title={t.devices.title} emphasis="raised">
          {#if answer.devices.length > 0}
            <Donut parts={answer.devices.map((device) => ({ label: device.item, value: device.visitors, valueText: String(device.visitors) }))} label={t.devices.title} total={t.devices.total(answer.devices.reduce((n, device) => n + device.visitors, 0))} size="small" />
          {:else}
            <p class="intro">{t.empty}</p>
          {/if}
        </Card>
      </Reveal>
    </div>

    <Reveal>
      <Card title={t.sources.title} emphasis="raised">
        {#if answer.referrers.length + answer.campaigns.length === 0}
          <p class="intro">{t.sources.none}</p>
        {:else}
          <ul class="sources">
            {#each answer.referrers as row (row.item)}
              <li><span class="kind">{t.sources.referrer}</span><span class="item">{row.item}</span><span class="n">{row.views}</span></li>
            {/each}
            {#each answer.campaigns as row (row.item)}
              <li><span class="kind">{t.sources.campaign}</span><span class="item">{row.item}</span><span class="n">{row.views}</span></li>
            {/each}
          </ul>
        {/if}
      </Card>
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

  /* The four figures: flat tiles standing on the page. */
  .figures {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(18ch, 1fr));
    gap: var(--cl-space-s);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .figure {
    display: grid;
    gap: var(--cl-space-3xs);
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
    box-shadow: var(--cl-elevation-rest);
  }

  .label {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(34ch, 1fr));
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
