<!-- PlansView: Revenue's Plans & prices, the service's plans and prices as an operator edits them: each plan's name, price, id and limits (a number, unlimited, or the hub's default), what it gives, and which one new customers start on; add and remove plans, then save the whole list, which is in force at once. Staff see it without changing it. -->
<script lang="ts">
  import type { PlanRow } from "../../../../../api/generated/tenancy.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content } from "../../content.ts";
  import type { PlansState } from "../../state.ts";

  interface Props {
    view: PlansState;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    /** Saves the whole list, in order. */
    onsave?: (plans: PlanRow[]) => void;
    /** Reads the plans again. */
    onretry?: () => void;
  }

  let { view, nav, onsave, onretry }: Props = $props();

  const t = content.plans;
  const shown = $derived(view.kind === "shown" ? view.plans : undefined);
  const canChange = $derived(shown?.can_change ?? false);

  /** A limit as the form edits it: a number, unlimited, or the hub's own. */
  type LimitChoice = { kind: "number" | "unlimited" | "default"; value: string };
  type Draft = { id: string; name: string; price: string; isDefault: boolean; limits: Record<string, LimitChoice>; features: string };

  function draftOf(plan: PlanRow, keys: string[]): Draft {
    const limits: Record<string, LimitChoice> = {};
    for (const key of keys) {
      if (!(key in plan.limits)) limits[key] = { kind: "default", value: "" };
      else if (plan.limits[key] === null) limits[key] = { kind: "unlimited", value: "" };
      else limits[key] = { kind: "number", value: String(plan.limits[key]) };
    }
    return { id: plan.id, name: plan.name, price: plan.price, isDefault: plan.default, limits, features: plan.features.join("\n") };
  }

  function rowOf(draft: Draft): PlanRow {
    const limits: Record<string, number | null> = {};
    for (const [key, choice] of Object.entries(draft.limits)) {
      if (choice.kind === "unlimited") limits[key] = null;
      else if (choice.kind === "number") limits[key] = Math.max(0, Math.floor(Number(choice.value) || 0));
    }
    return {
      id: draft.id.trim(),
      name: draft.name,
      price: draft.price,
      default: draft.isDefault,
      limits,
      features: draft.features.split("\n").map((line) => line.trim()).filter(Boolean),
    };
  }

  let drafts = $state<Draft[]>([]);
  $effect(() => {
    if (shown) drafts = shown.plans.map((plan) => draftOf(plan, shown.limit_keys));
  });

  function add() {
    const keys = shown?.limit_keys ?? [];
    const n = drafts.length + 1;
    drafts = [
      ...drafts,
      draftOf({ id: `${t.newPlan.id}-${n}`, name: t.newPlan.name, price: t.newPlan.price, default: false, limits: {}, features: [] }, keys),
    ];
  }

  function remove(index: number) {
    drafts = drafts.filter((_, at) => at !== index);
  }

  function makeDefault(index: number) {
    drafts = drafts.map((draft, at) => ({ ...draft, isDefault: at === index }));
  }

  function save(event: SubmitEvent) {
    event.preventDefault();
    onsave?.(drafts.map(rowOf));
  }

  const kinds = [
    { value: "number", label: "" },
    { value: "unlimited", label: t.unlimited },
    { value: "default", label: t.hubDefault },
  ];
</script>

{#snippet status()}
  {#if shown}
    <Badge>{t.count(shown.plans.length)}</Badge>
    {#if !shown.saved}<Badge tone="warning">{t.fromSite}</Badge>{/if}
  {/if}
{/snippet}

{#snippet action()}
  {#if shown && canChange}
    <Button tone="accent" emphasis="solid" type="submit" form="plans-form" busy={view.kind === "shown" && view.busy}>
      {view.kind === "shown" && view.busy ? t.saving : t.save}
    </Button>
  {/if}
{/snippet}

{#snippet help()}
  {#each t.help as line, index (index)}<p class="help">{line}</p>{/each}
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} {status} {action} helpLabel={content.how} {help}>

  {#if view.kind === "loading"}
    <p class="muted" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={content.refusals[view.error.code]?.title ?? content.refusedTitle} live>
      {view.error.message}
      {#snippet next()}
        <Button onclick={onretry}>{content.retry}</Button>
      {/snippet}
    </Notice>
  {:else if shown}
    {#if view.error}
      <Notice tone="danger" title={content.refusals[view.error.code]?.title ?? content.changeRefused} live>{view.error.message}</Notice>
    {:else if view.done}
      <Notice tone="success" title={t.saved} live />
    {/if}
    {#if !canChange}
      <Notice tone="info" title={content.staffOnly.title}>{content.staffOnly.needs("plans:manage")}</Notice>
    {/if}

    <form class="list" id="plans-form" onsubmit={save}>
      {#each drafts as draft, index (index)}
        <Card title={draft.name || draft.id} emphasis={draft.isDefault ? "raised" : "flat"}>
          {#snippet actions()}
            {#if canChange}
              <Button
                tone={draft.isDefault ? "accent" : "neutral"}
                emphasis={draft.isDefault ? "solid" : "outline"}
                disabled={draft.isDefault}
                onclick={() => makeDefault(index)}>{t.columns.default}</Button
              >
              <Button tone="danger" emphasis="quiet" disabled={drafts.length <= 1} onclick={() => remove(index)}>{t.remove}</Button>
            {/if}
          {/snippet}
          <div class="fields" data-plan={draft.id}>
            <Field label={t.columns.name} bind:value={draft.name} required disabled={!canChange} />
            <Field label={t.columns.price} bind:value={draft.price} required disabled={!canChange} />
            <Field label={t.columns.id} bind:value={draft.id} required disabled={!canChange} />
          </div>
          <div class="limits">
            {#each shown.limit_keys as key (key)}
              <div class="limit">
                <Select
                  label={t.limit(key)}
                  options={kinds.map((kind) => ({ ...kind, label: kind.value === "number" ? t.limit(key) : kind.label }))}
                  bind:value={draft.limits[key]!.kind}
                  disabled={!canChange}
                />
                {#if draft.limits[key]!.kind === "number"}
                  <Field label={t.limit(key)} type="number" width="fit" bind:value={draft.limits[key]!.value} disabled={!canChange} />
                {/if}
              </div>
            {/each}
          </div>
          <Field label={t.features} multiline bind:value={draft.features} disabled={!canChange} />
        </Card>
      {/each}
      {#if canChange}
        <div class="row">
          <Button emphasis="outline" onclick={add}>{t.add}</Button>
          <Button tone="accent" type="submit" busy={view.busy}>{view.busy ? t.saving : t.save}</Button>
        </div>
      {/if}
    </form>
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

  .list {
    display: grid;
    gap: var(--cl-space-s);
  }

  .fields {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(24ch, 1fr));
    gap: var(--cl-space-s);
  }

  .limits {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(28ch, 1fr));
    gap: var(--cl-space-s);
    margin-block: var(--cl-space-s);
  }

  .limit {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: flex-end;
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    justify-content: flex-end;
  }
</style>
