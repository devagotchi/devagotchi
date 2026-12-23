<!-- InvitesView: Cloud Admin › Sign-ups › Invites (ADR 0020). Make an invite (one person or many, live for some days, a plan, an early-adopter offer), its link and code shown this once; every invite, newest first, with its state, its uses and who used it; revoke one. Staff without invites:manage only see. Draws only: +page.svelte calls the engine. -->
<script lang="ts">
  import type { ApiError } from "../../../../../api/call.ts";
  import type { InviteRow } from "../../../../../api/generated/tenancy.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Checkbox from "#coldlight/primitives/Checkbox/Checkbox.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import Table from "#coldlight/primitives/Table/Table.svelte";
  import { content as t } from "./content.ts";
  import { blankInvite, day, type InviteChoice, type InvitesState } from "./state.ts";

  interface Props {
    view: InvitesState;
    nav?: PageNav;
    onmake?: (choice: InviteChoice) => void;
    onrevoke?: (id: string) => void;
    onretry?: () => void;
  }

  let { view, nav, onmake, onrevoke, onretry }: Props = $props();

  let choice = $state<InviteChoice>(blankInvite());
  const shown = $derived(view.kind === "shown" ? view.invites : undefined);
  const plans = $derived([{ value: "", label: t.form.defaultPlan }, ...(shown?.plans ?? []).map((plan) => ({ value: plan.id, label: plan.name }))]);
  const uses = [
    { value: "one", label: t.form.usesOne },
    { value: "many", label: t.form.usesMany },
  ];
  const columns = [
    { key: "invite", label: t.list.columns.invite },
    { key: "state", label: t.list.columns.state },
    { key: "uses", label: t.list.columns.uses },
    { key: "expires", label: t.list.columns.expires },
    { key: "gives", label: t.list.columns.gives },
    { key: "by", label: t.list.columns.by },
    { key: "actions", label: t.list.columns.actions, labelHidden: true },
  ];
  const tone = (state: string) => (state === "live" ? "success" : state === "revoked" ? "danger" : "neutral");

  function make(event: SubmitEvent) {
    event.preventDefault();
    onmake?.(choice);
  }
</script>

{#snippet refusal(error: ApiError, title: string)}
  <Notice tone="danger" title={t.refusals[error.code] ?? title} live>
    {error.message}
    {#snippet next()}
      {#if onretry}<Button onclick={onretry}>{t.retry}</Button>{/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet cell(row: InviteRow, key: string)}
  {#if key === "invite"}
    <span class="who">{row.label || t.list.ending(row.hint)}<code class="id">{t.list.ending(row.hint)}</code></span>
  {:else if key === "state"}
    <Badge tone={tone(row.state)}>{t.list.states[row.state] ?? row.state}</Badge>
  {:else if key === "uses"}
    {t.list.uses(row.uses, row.uses_max)}
  {:else if key === "expires"}
    {day(row.expires_at)}
  {:else if key === "gives"}
    {row.plan_name ?? t.form.defaultPlan}{#if row.basis === "comped"}, {t.list.early(row.cohort)}{/if}
  {:else if key === "by"}
    {row.used_by.length > 0 ? row.used_by.map((use) => use.username).join(", ") : t.list.nobody}
  {:else if key === "actions" && shown?.can_change && row.state === "live"}
    {@const busy = view.kind === "shown" && view.busy === row.id}
    <Button aria-label={t.list.revokeLabel(row.label || row.hint)} {busy} onclick={() => onrevoke?.(row.id)}>{t.list.revoke}</Button>
  {/if}
{/snippet}

{#snippet status()}
  {#if shown}<Badge tone="accent">{t.rule[shown.sign_up] ?? shown.sign_up}</Badge>{/if}
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} {status}>
  {#if view.kind === "loading"}
    <p class="note" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error, t.refusedTitle)}
  {:else}
    {#if view.error}
      {@render refusal(view.error, t.changeRefused)}
    {/if}
    {#if view.made}
      <Notice tone="success" title={t.made.title} live>
        {t.made.body}
        <div class="made">
          <span class="note">{t.made.link}</span>
          <Code code={view.made.link} copyLabel={t.made.copy} copiedLabel={t.made.copied} copyFailedLabel={t.made.copyFailed} />
          <span class="note">{t.made.code}</span>
          <Code code={view.made.code} copyLabel={t.made.copy} copiedLabel={t.made.copied} copyFailedLabel={t.made.copyFailed} />
        </div>
      </Notice>
    {/if}
    {#if view.invites.can_change}
      <Card title={t.form.title}>
        <form class="form" onsubmit={make}>
          <Field label={t.form.label} bind:value={choice.label} hint={t.form.labelHint} maxlength={80} />
          <div class="pair">
            <Select label={t.form.uses} options={uses} bind:value={choice.uses} />
            <Select label={t.form.days} options={t.form.dayChoices} bind:value={choice.days} />
          </div>
          <Select label={t.form.plan} options={plans} bind:value={choice.plan} />
          <Checkbox label={t.form.early} checked={choice.early} onchange={(checked) => (choice.early = checked)} />
          {#if choice.early}
            <div class="pair">
              <Field label={t.form.cohort} bind:value={choice.cohort} hint={t.form.cohortHint} />
              <Field label={t.form.ends} bind:value={choice.ends} placeholder="YYYY-MM-DD" />
            </div>
          {/if}
          <div class="actions">
            <Button tone="accent" type="submit" busy={view.busy === "make"}>{t.form.submit}</Button>
          </div>
        </form>
      </Card>
    {:else}
      <Notice tone="info" title={t.staffOnly} />
    {/if}
    <Table caption={t.list.caption} {columns} rows={view.invites.invites} rowKey={(row) => row.id} {cell}>
      {#snippet empty()}
        <Notice tone="info" title={t.list.empty.title}>{t.list.empty.body}</Notice>
      {/snippet}
    </Table>
  {/if}
</PageShell>

<style>
  .form {
    display: grid;
    gap: var(--cl-space-s);
  }

  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 22ch), 1fr));
    gap: var(--cl-space-s);
  }

  .actions {
    display: flex;
    gap: var(--cl-space-s);
  }

  .made {
    display: grid;
    gap: var(--cl-space-2xs);
    margin-block-start: var(--cl-space-xs);
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .who {
    display: grid;
  }

  .id {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }
</style>
