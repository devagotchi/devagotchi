<!-- CustomersView: Customers' Accounts, every customer of the hosted hub, those waiting first, with their plan and how it is held and whether their space is suspended; each one's name opens their page (customerHref); an operator lets them in and changes a plan (comped for a cohort until a day), staff only see. Who gets in is set on Sign-ups. -->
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
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content } from "../../content.ts";
  import { customerHref, isPage, type ConsoleState } from "../../state.ts";

  interface Props {
    view: ConsoleState;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    /** Lets a waiting customer in, on their assigned plan. */
    onadmit?: (tenant: string) => void;
    /** Puts a customer on a plan, held as the form says. */
    onplan?: (change: PlanSet) => void;
    /** Reads the console again. */
    onretry?: () => void;
    /** Goes to a page a refusal named as its `next`. */
    onnext?: (path: string) => void;
  }

  let { view, nav, onadmit, onplan, onretry, onnext }: Props = $props();

  const t = content.customers;
  const shown = $derived(view.kind === "shown" ? view.console : undefined);
  const waiting = $derived(shown?.customers.filter((row) => row.waiting).length ?? 0);
  const columns = [
    { key: "who", label: t.columns.who },
    { key: "status", label: t.columns.status },
    { key: "plan", label: t.columns.plan },
    { key: "signIns", label: t.columns.signIns },
    { key: "active", label: t.columns.active },
    { key: "actions", label: t.columns.actions, labelHidden: true },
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
    <span class="who"><!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's own page of this customer -->
      <a class="name" href={customerHref(row.tenant)}>{row.name ?? row.username ?? row.email ?? row.tenant}</a>{#if row.username || row.email}<span class="note">{[row.username ? content.person.username(row.username) : "", row.email ?? ""].filter(Boolean).join(" · ")}</span>{/if}<code class="id">{row.tenant}</code>{#if row.hosts[0]}<span class="note">{row.hosts[0]}</span>{/if}{#if row.made_by}<span class="note">{t.madeBy(row.made_by)}</span>{/if}</span>
  {:else if key === "status"}
    <span class="badges">
      {#if row.waiting}<Badge tone="pending">{t.waiting}</Badge>{:else}<Badge tone="success">{t.in}</Badge>{/if}
      {#if row.suspended_at}<Badge tone="danger">{t.suspended}</Badge>{/if}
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
        <Button tone="accent" emphasis="solid" aria-label={view.kind === "shown" && view.busy === row.tenant ? t.lettingLabel(row.tenant) : t.letInLabel(row.tenant)} busy={view.kind === "shown" && view.busy === row.tenant} onclick={() => onadmit?.(row.tenant)}>
          {view.kind === "shown" && view.busy === row.tenant ? t.letting : t.letIn}
        </Button>
      {/if}
      <Button emphasis="quiet" aria-label={t.changeLabel(row.tenant)} onclick={() => edit(row)}>{t.change}</Button>
    </span>
  {/if}
{/snippet}

{#snippet status()}
  {#if shown}
    <Badge>{t.count(shown.customers.length)}</Badge>
    {#if waiting > 0}<Badge tone="pending">{content.signups.waiting(waiting)}</Badge>{/if}
  {/if}
{/snippet}

{#snippet help()}
  {#each t.help as line, index (index)}<p class="help">{line}</p>{/each}
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} {status} helpLabel={content.how} {help}>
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
    <Table caption={t.caption} {columns} rows={view.console.customers} rowKey={(row) => row.tenant} {cell}>
      {#snippet empty()}
        <Notice tone="info" title={t.empty.title}>{t.empty.body}</Notice>
      {/snippet}
    </Table>
  {/if}
</PageShell>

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
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  .note {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .name {
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
    overflow-wrap: anywhere;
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
