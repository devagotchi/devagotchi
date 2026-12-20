<!-- CustomersView: every customer of the hosted hub, those waiting first, with their plan and how it is held; an operator lets them in and changes a plan (comped for a cohort until a day), staff only see. -->
<script lang="ts">
  import type { ApiError } from "../../../../../api/call.ts";
  import type { CustomerRow, PlanSet } from "../../../../../api/generated/tenancy.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import Table from "#coldlight/primitives/Table/Table.svelte";
  import { content } from "../../content.ts";
  import { isPage, type ConsoleState } from "../../state.ts";

  interface Props {
    view: ConsoleState;
    /** Lets a waiting customer in, on their assigned plan. */
    onadmit?: (tenant: string) => void;
    /** Puts a customer on a plan, held as the form says. */
    onplan?: (change: PlanSet) => void;
    /** Sets who gets in: `open` or `early_access`. */
    onsignup?: (mode: string) => void;
    /** Reads the console again. */
    onretry?: () => void;
    /** Goes to a page a refusal named as its `next`. */
    onnext?: (path: string) => void;
  }

  let { view, onadmit, onplan, onsignup, onretry, onnext }: Props = $props();

  const t = content.customers;
  const shown = $derived(view.kind === "shown" ? view.console : undefined);
  const columns = [
    { key: "who", label: t.columns.who },
    { key: "status", label: t.columns.status },
    { key: "plan", label: t.columns.plan },
    { key: "signIns", label: t.columns.signIns },
    { key: "active", label: t.columns.active },
    { key: "actions", label: t.columns.actions },
  ];

  const planName = (id: string | null) =>
    shown?.plans.find((plan) => plan.id === id)?.name ?? shown?.plans.find((plan) => plan.default)?.name ?? content.customers.defaultPlan;
  const defaultPlan = $derived(shown?.plans.find((plan) => plan.default)?.id);

  // The plan being changed, in a dialog, and its fields.
  let editing = $state<CustomerRow | undefined>();
  let open = $state(false);
  let plan = $state("");
  let basis = $state("standard");
  let cohort = $state("");
  let ends = $state("");
  let note = $state("");

  function edit(row: CustomerRow) {
    editing = row;
    plan = row.plan ?? defaultPlan ?? "";
    basis = row.basis;
    cohort = row.cohort;
    ends = row.ends_at == null ? "" : new Date(row.ends_at * 1000).toISOString().slice(0, 10);
    note = row.note ?? "";
    open = true;
  }

  function save(event: SubmitEvent) {
    event.preventDefault();
    if (!editing) return;
    onplan?.({ tenant: editing.tenant, plan, basis, cohort: cohort.trim(), ends: basis === "comped" ? ends.trim() : "", note: note.trim() });
    open = false;
  }
</script>

{#snippet refusal(error: ApiError, title: string)}
  <Notice tone="danger" title={content.refusals[error.code]?.title ?? title} live>
    {error.message}
    {#snippet next()}
      {#if isPage(error.next) && error.next !== content.paths.customers}
        <Button tone="accent" onclick={() => onnext?.(error.next as string)}>{content.refusals[error.code]?.action ?? content.goNext}</Button>
      {:else if onretry}
        <Button onclick={onretry}>{content.refusals[error.code]?.action ?? content.retry}</Button>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet cell(row: CustomerRow, key: string)}
  {#if key === "who"}
    <span class="who"><code class="id">{row.tenant}</code>{#if row.hosts[0]}<span class="note">{row.hosts[0]}</span>{/if}{#if row.made_by}<span class="note">{t.madeBy(row.made_by)}</span>{/if}</span>
  {:else if key === "status"}
    <span class="badges">
      {#if row.waiting}<Badge tone="pending">{t.waiting}</Badge>{:else}<Badge tone="success">{t.in}</Badge>{/if}
      {#if row.secured}<Badge>{t.secured}</Badge>{:else}<Badge tone="warning">{t.notSecured}</Badge>{/if}
    </span>
  {:else if key === "plan"}
    <span class="who">
      <span>{planName(row.plan)} <Badge tone={row.basis === "comped" ? "accent" : "neutral"}>{t.basis[row.basis] ?? row.basis}</Badge></span>
      {#if row.cohort}<span class="note">{t.cohort(row.cohort)}</span>{/if}
      {#if row.ends_at}<span class="note">{t.until(content.time(row.ends_at))}</span>{/if}
    </span>
  {:else if key === "signIns"}
    {row.sign_ins.length ? row.sign_ins.join(", ") : t.noSignIns}
  {:else if key === "active"}
    {row.last_active ? content.time(row.last_active) : t.never}
  {:else if key === "actions" && shown?.can_change}
    <span class="actions">
      {#if row.waiting}
        <Button tone="accent" emphasis="solid" aria-label={t.letInLabel(row.tenant)} busy={view.kind === "shown" && view.busy === row.tenant} onclick={() => onadmit?.(row.tenant)}>
          {view.kind === "shown" && view.busy === row.tenant ? t.letting : t.letIn}
        </Button>
      {/if}
      <Button emphasis="quiet" aria-label={t.changeLabel(row.tenant)} onclick={() => edit(row)}>{t.change}</Button>
    </span>
  {/if}
{/snippet}

<section class="console">
  <h1 class="title">{content.title}</h1>
  <p class="intro">{content.intro}</p>

  {#if view.kind === "loading"}
    <p class="note" role="status">{content.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error, content.refusedTitle)}
  {:else}
    {#if view.error}
      {@render refusal(view.error, content.changeRefused)}
    {/if}
    {#if !view.console.can_change}
      <Notice tone="info" title={content.staffOnly.title}>{content.staffOnly.needs("customers:manage")}</Notice>
    {/if}
    <div class="sign-up" id="sign-up">
      <p class="note">{content.signUp[view.console.sign_up] ?? view.console.sign_up}</p>
      {#if view.console.can_change}
        <div class="choice" role="group" aria-label={content.signUpChoice.label}>
          {#each ["open", "early_access"] as const as mode (mode)}
            <Button
              tone={view.console.sign_up === mode ? "accent" : "neutral"}
              emphasis={view.console.sign_up === mode ? "solid" : "outline"}
              busy={view.busy === "sign-up"}
              disabled={view.console.sign_up === mode}
              onclick={() => onsignup?.(mode)}>{content.signUpChoice[mode]}</Button
            >
          {/each}
        </div>
      {/if}
    </div>
    <Table caption={t.caption} {columns} rows={view.console.customers} rowKey={(row) => row.tenant} {cell}>
      {#snippet empty()}
        <Notice tone="info" title={t.empty.title}>{t.empty.body}</Notice>
      {/snippet}
    </Table>
  {/if}
</section>

<Dialog bind:open title={editing ? content.plan.title(editing.tenant) : ""} description={content.plan.description} closeLabel={content.plan.close} onclose={() => (editing = undefined)}>
  <form class="form" id="plan-form" onsubmit={save}>
    <Select label={content.plan.plan} options={(shown?.plans ?? []).map((each) => ({ value: each.id, label: each.name }))} bind:value={plan} required />
    <Select label={content.plan.basis} options={Object.entries(t.basis).map(([value, label]) => ({ value, label }))} bind:value={basis} required />
    <Field label={content.plan.cohort} hint={content.plan.cohortHint} bind:value={cohort} autocomplete="off" />
    {#if basis === "comped"}
      <Field label={content.plan.ends} hint={content.plan.endsHint} bind:value={ends} autocomplete="off" />
    {/if}
    <Field label={content.plan.note} bind:value={note} autocomplete="off" />
  </form>
  {#snippet actions()}
    <Button onclick={() => (open = false)}>{content.plan.cancel}</Button>
    <Button type="submit" tone="accent" emphasis="solid" form="plan-form">{content.plan.save}</Button>
  {/snippet}
</Dialog>

<style>
  .console {
    display: grid;
    gap: var(--cl-space-s);
    padding: var(--cl-space-m) var(--cl-space-s);
  }

  .title {
    margin: 0;
    font: var(--cl-type-heading);
  }

  .intro {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .sign-up {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-s);
    align-items: center;
    justify-content: space-between;
  }

  .choice {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
  }

  .note {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .who {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .id {
    font: var(--cl-type-small);
  }

  .badges,
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs);
  }

  .form {
    display: grid;
    gap: var(--cl-space-s);
  }
</style>
