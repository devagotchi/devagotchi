<!-- PlanCard: a customer's plan now and how it is held (standard, comped for a cohort until a day, or paid), how it came to be (each wait, admission and change, when and by whom), what they hold against each of its limits, and their AI calls over the last days when the viewer may read usage; staff who manage customers change it in a dialog with the console's choices (tenancy_plan_set). Draws only. -->
<script lang="ts">
  import type { CustomerAnswer, CustomerEvent, LimitUse, PlanSet, TenantUsage } from "../../../../../api/generated/tenancy.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Meter from "#coldlight/primitives/Meter/Meter.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import Timeline from "#coldlight/primitives/Timeline/Timeline.svelte";
  import { content as shared } from "../../content.ts";
  import { content as t } from "./content.ts";
  import { day, toneOf } from "./state.ts";

  interface Props {
    answer: CustomerAnswer;
    /** What the space used over the last days, when the viewer may read usage. */
    usage?: TenantUsage;
    /** The days `usage` sums. */
    days?: number;
    busy?: boolean;
    onplan?: (change: PlanSet) => void;
  }

  let { answer, usage, days = 30, busy = false, onplan }: Props = $props();

  const row = $derived(answer.customer);
  const planName = (id: string | null) =>
    answer.plans.find((plan) => plan.id === id)?.name ?? answer.plans.find((plan) => plan.default)?.name ?? t.plan.defaultPlan;

  function limitText(limit: LimitUse): string {
    if (limit.most !== null) return t.plan.used(limit.used, limit.most);
    return limit.unlimited ? t.plan.unlimited(limit.used) : t.plan.hubDefault(limit.used);
  }

  const by = (event: CustomerEvent) => (event.by ? t.by(event.by) : event.actor === "hub" ? t.byService : t.by(event.actor));

  // The plan being changed, in a dialog, and its fields: the customer's grant to start with.
  let open = $state(false);
  let plan = $state("");
  let basis = $state("standard");
  let cohort = $state("");
  let ends = $state("");
  let note = $state("");

  function edit() {
    plan = row.plan ?? answer.plans.find((each) => each.default)?.id ?? "";
    basis = row.basis;
    cohort = row.cohort;
    ends = row.ends_at == null ? "" : day(row.ends_at);
    note = row.note ?? "";
    open = true;
  }

  function save(event: SubmitEvent) {
    event.preventDefault();
    onplan?.({ tenant: row.tenant, plan, basis, cohort: cohort.trim(), ends: basis === "comped" ? ends.trim() : "", note: note.trim() });
    open = false;
  }
</script>

<Card title={t.plan.title}>
  {#snippet actions()}
    {#if answer.can_change}
      <Button {busy} onclick={edit}>{t.actions.plan}</Button>
    {/if}
  {/snippet}
  <p class="now">
    <span class="name">{planName(row.plan)}</span>
    <Badge tone={row.basis === "comped" ? "accent" : "neutral"}>{shared.customers.basis[row.basis] ?? row.basis}</Badge>
    {#if row.cohort}<span class="note">{t.plan.cohort(row.cohort)}</span>{/if}
    {#if row.ends_at}<span class="note">{t.plan.until(t.day(row.ends_at))}</span>{/if}
  </p>

  <h3 class="subtitle">{t.plan.usage}</h3>
  <div class="limits">
    {#each answer.limits as limit (limit.key)}
      {#if limit.most !== null}
        <Meter label={t.plan.limit(limit.key)} value={limit.used} max={limit.most} valueText={limitText(limit)} tone={limit.used >= limit.most ? "warning" : "accent"} />
      {:else}
        <p class="limit"><span>{t.plan.limit(limit.key)}</span> <span class="note">{limitText(limit)}</span></p>
      {/if}
    {/each}
  </div>
  {#if usage}
    <p class="note">{t.plan.calls(days, usage.totals.calls)}{#if usage.last_day}, {t.plan.lastDay(usage.last_day)}{/if}</p>
  {/if}

  <h3 class="subtitle">{t.plan.history}</h3>
  <Timeline items={answer.history} key={(event) => String(event.seq)} label={t.plan.history} tone={toneOf}>
    {#snippet item(event)}
      <span class="step"><span class="what">{t.events[event.event] ?? event.event}</span>{#if event.detail}<span class="detail">{event.detail}</span>{/if}<span class="note">{t.time(event.at)} · {by(event)}</span></span>
    {/snippet}
    {#snippet empty()}<p class="note">{t.plan.historyEmpty}</p>{/snippet}
  </Timeline>
</Card>

<Dialog bind:open title={shared.plan.title(row.name ?? row.tenant)} description={shared.plan.description} closeLabel={shared.plan.close}>
  <form class="form" id="customer-plan-form" onsubmit={save}>
    <Select label={shared.plan.plan} options={answer.plans.map((each) => ({ value: each.id, label: each.name }))} bind:value={plan} required />
    <Select label={shared.plan.basis} options={Object.entries(shared.customers.basis).map(([value, label]) => ({ value, label }))} bind:value={basis} required />
    <Field label={shared.plan.cohort} hint={shared.plan.cohortHint} bind:value={cohort} autocomplete="off" />
    {#if basis === "comped"}
      <Field label={shared.plan.ends} hint={shared.plan.endsHint} bind:value={ends} autocomplete="off" />
    {/if}
    <Field label={shared.plan.note} bind:value={note} autocomplete="off" />
  </form>
  {#snippet actions()}
    <Button onclick={() => (open = false)}>{shared.plan.cancel}</Button>
    <Button type="submit" tone="accent" emphasis="solid" form="customer-plan-form">{shared.plan.save}</Button>
  {/snippet}
</Dialog>

<style>
  .now {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
    align-items: center;
    margin: 0;
  }

  .name {
    font: var(--cl-type-label);
  }

  .subtitle {
    margin: var(--cl-space-s) 0 var(--cl-space-2xs);
    font: var(--cl-type-label);
  }

  .limits {
    display: grid;
    gap: var(--cl-space-2xs);
  }

  .limit {
    display: flex;
    flex-wrap: wrap;
    justify-content: space-between;
    gap: var(--cl-space-2xs);
    margin: 0;
  }

  .step {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .what {
    font: var(--cl-type-label);
  }

  .detail {
    overflow-wrap: anywhere;
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .form {
    display: grid;
    gap: var(--cl-space-s);
  }
</style>
