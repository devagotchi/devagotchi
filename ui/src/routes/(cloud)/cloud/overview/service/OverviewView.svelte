<!-- OverviewView: Overview's Summary, the service at a glance, for its staff. How far setup is (to the Setup page) and who waits (to the waiting list) first, then customers (in, waiting, on a paid plan, comped), AI calls and failures over 7, 30 or 90 days, how the service runs, the plan mix, the busiest tools across every customer, and the most active customers. The customers' tiles are drawn only with the console's answer and the usage's only with the usage's: a role holding one of them sees that one (Support has no usage; the engine answers it). -->
<script lang="ts">
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import List from "#coldlight/primitives/List/List.svelte";
  import BarChart from "#coldlight/primitives/BarChart/BarChart.svelte";
  import CountUp from "#coldlight/primitives/CountUp/CountUp.svelte";
  import Donut from "#coldlight/primitives/Donut/Donut.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content } from "../../content.ts";
  import { setupProgress, setupSteps } from "../../setup.ts";
  import { isPage, type OverviewState } from "../../state.ts";
  import Health from "./Health.svelte";
  import Builtin from "./Builtin.svelte";
  import type { BuiltinAnswer } from "../../../../../api/generated/identity.ts";

  interface Props {
    view: OverviewState;
    /** Whether this edition has Billing, for the setup's payments step. */
    billing?: boolean;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    /** Reads usage over another range of days. */
    onrange?: (days: number) => void;
    /** Reads the overview again. */
    onretry?: () => void;
    /** Goes to one of the hub's pages. */
    onnext?: (path: string) => void;
    /** The built-in account and its last sign-ins, when this person may see the service. */
    builtin?: BuiltinAnswer;
    /** Now, in seconds. */
    now?: number;
  }

  let { view, billing = false, nav, onrange, onretry, onnext, builtin, now = Math.floor(Date.now() / 1000) }: Props = $props();

  const t = content.overview;
  const shown = $derived(view.kind === "shown" ? view : undefined);
  const console = $derived(shown?.console);
  const usage = $derived(shown?.usage);
  const customers = $derived(console?.customers ?? []);
  const waiting = $derived(customers.filter((row) => row.waiting).length);
  const paid = $derived(customers.filter((row) => row.basis === "paid").length);
  const comped = $derived(customers.filter((row) => row.basis === "comped").length);
  const active = $derived(usage?.tenants.filter((tenant) => tenant.totals.calls > 0).length ?? 0);
  const defaultPlan = $derived(console?.plans.find((plan) => plan.default)?.id);
  // Each plan the site offers, with how many customers are on it (a customer with none is on the default).
  const mix = $derived(
    (console?.plans ?? []).map((plan) => ({
      plan,
      count: customers.filter((row) => (row.plan ?? defaultPlan) === plan.id).length,
    })),
  );
  // How far setup is: the Setup page lists the steps.
  const setup = $derived(shown?.service ? setupProgress(setupSteps(shown.service, shown.dns, billing)) : undefined);
  const top = $derived([...(usage?.tenants ?? [])].sort((a, b) => b.totals.calls - a.totals.calls).slice(0, 5));

  // The range shown, and the one picked: a new pick reads usage over it.
  let days = $state("30");
  $effect(() => {
    if (usage) days = String(usage.days);
  });
  $effect(() => {
    if (usage && days !== String(usage.days)) onrange?.(Number(days));
  });
</script>

{#snippet help()}
  {#each t.help as line, index (index)}<p class="help">{line}</p>{/each}
{/snippet}

{#snippet range()}
  {#if usage}
    <Select
      label={t.range}
      width="fit"
      options={usage.ranges.map((each) => ({ value: String(each), label: t.rangeOption(each) }))}
      bind:value={days}
    />
  {/if}
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} action={range} helpLabel={content.how} {help}>
  {#if view.kind === "loading"}
    <p class="muted" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={content.refusals[view.error.code]?.title ?? content.refusedTitle} live>
      {view.error.message}
      {#snippet next()}
        {#if isPage(view.error.next) && view.error.next !== "/"}
          <Button tone="accent" onclick={() => onnext?.(view.error.next as string)}>{content.goNext}</Button>
        {:else}
          <Button onclick={onretry}>{content.retry}</Button>
        {/if}
      {/snippet}
    </Notice>
  {:else if shown}
    {#if setup && setup.done < setup.of}
      <Notice tone="info" title={t.setupLeft(setup.done, setup.of)}>
        {#snippet next()}
          <Button tone="accent" emphasis="solid" onclick={() => onnext?.(content.paths.setup)}>{t.continueSetup}</Button>
        {/snippet}
      </Notice>
    {/if}
    {#if waiting > 0}
      <Notice tone="warning" title={t.waitingAction(waiting)}>
        {#snippet next()}
          <Button tone="accent" onclick={() => onnext?.(content.paths.signups)}>{t.openWaiting}</Button>
        {/snippet}
      </Notice>
    {/if}
    {#if usage && !usage.metered}
      <Notice tone="info" title={t.notMetered} />
    {/if}

    {#if console || usage}
      <Reveal step={2}>
        <dl class="stats">
          {#if console}
            <div class="stat"><dt>{t.tiles.customers}</dt><dd><CountUp value={customers.length} /></dd></div>
            <div class="stat"><dt>{t.tiles.waiting}</dt><dd><CountUp value={waiting} /></dd></div>
            <div class="stat"><dt>{t.tiles.paid}</dt><dd><CountUp value={paid} /></dd></div>
            <div class="stat"><dt>{t.tiles.comped}</dt><dd><CountUp value={comped} /></dd></div>
          {/if}
          {#if usage}
            <div class="stat"><dt>{t.tiles.calls(usage.days)}</dt><dd><CountUp value={usage.total.calls} /></dd></div>
            <div class="stat"><dt>{t.tiles.errors}</dt><dd><CountUp value={usage.total.errors} /></dd></div>
            <div class="stat"><dt>{t.tiles.active(usage.days)}</dt><dd><CountUp value={active} /></dd></div>
          {/if}
        </dl>
      </Reveal>
    {/if}

    {#if shown.service}
      <Reveal step={3}><Health service={shown.service} /></Reveal>
      {#if builtin}<Reveal step={3}><Builtin {builtin} {now} /></Reveal>{/if}
    {/if}

    {#if console || usage}
      <Reveal step={4}>
        <div class="columns">
          {#if console}
            <Card title={t.plans.title} description={t.plans.description}>
              <Donut
                label={t.plans.title}
                total={String(customers.length)}
                parts={mix.map((each) => ({ label: each.plan.name, value: each.count, valueText: t.plans.count(each.count) }))}
                size="large"
              />
            </Card>
          {/if}
          {#if usage}
            <Card title={t.tools.title} description={t.tools.description}>
              {#if usage.tools.length === 0}
                <p class="muted">{t.top.empty}</p>
              {:else}
                <BarChart
                  label={t.tools.title}
                  bars={usage.tools.slice(0, 8).map((tool) => ({ label: tool.tool, value: tool.totals.calls, valueText: t.tools.calls(tool.totals.calls) }))}
                />
              {/if}
            </Card>
          {/if}
        </div>
      </Reveal>
    {/if}

    {#if usage}
      <Reveal step={5}>
      <Card title={t.top.title}>
        <List items={top} key={(tenant) => tenant.tenant} label={t.top.label} density="compact">
          {#snippet item(tenant)}
            <div class="tenant" data-tenant={tenant.tenant}>
              <code class="id">{tenant.tenant}</code>
              <span class="small">{console?.plans.find((plan) => plan.id === tenant.plan)?.name ?? tenant.plan} · {content.customers.basis[tenant.basis] ?? tenant.basis}</span>
              <strong>{t.top.calls(tenant.totals.calls)}</strong>
            </div>
          {/snippet}
          {#snippet empty()}
            <p class="muted">{t.top.empty}</p>
          {/snippet}
        </List>
      </Card>
      </Reveal>
    {/if}
  {/if}
</PageShell>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .small {
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .stats {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(18ch, 1fr));
    gap: var(--cl-space-s);
    margin: 0;
  }

  .stat {
    display: grid;
    gap: var(--cl-space-3xs);
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
  }

  .stat dt {
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .stat dd {
    margin: 0;
    font: var(--cl-type-title);
    font-weight: var(--cl-weight-bold);
  }

  .columns {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(36ch, 1fr));
    gap: var(--cl-space-m);
  }

  .tenant {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    gap: var(--cl-space-s);
    align-items: center;
  }

  .id {
    overflow: hidden;
    font-family: var(--cl-font-mono);
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>
