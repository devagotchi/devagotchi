<!-- FieldsView: Settings › Sign-up fields (identity_fields_get): a table of the fields an account says (first and last name, username, email, age) by kind of account (every customer, the customers of each plan, staff), each cell a choice of Required, Asked (optional) or Not asked, a plan's cell starting as every customer's, a locked cell showing what it holds and its field why; a preview of the sign-up form for the kind chosen, with the edits not yet saved; for someone with settings:manage, the edits reviewed in the app's own confirm step and saved at once (identity_fields_set), each on the audit chain; the latest changes, with who and when, under them. Draws only: the page asks the engine. -->
<script lang="ts">
  import type { ApiError } from "../../../../../api/call.ts";
  import type { AccountField, Ask, FieldChange, FieldsAnswer, FieldsRow } from "../../../../../api/generated/identity.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import Table from "#coldlight/primitives/Table/Table.svelte";
  import Timeline from "#coldlight/primitives/Timeline/Timeline.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { content as t } from "./content.ts";
  import {
    FIELDS,
    askText,
    asksWith,
    cellOf,
    cellKey,
    changeText,
    changesOf,
    fieldText,
    formOf,
    historyText,
    rowKey,
    rowText,
    setTo,
    type Edits,
    type FieldsState,
  } from "./state.ts";

  interface Props {
    view: FieldsState;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    /** Starts with these edits, not yet saved: for the stories. */
    start?: Edits;
    /** Keeps these cells, all or none. */
    onsave?: (changes: FieldChange[]) => void;
    /** Reads the fields again. */
    onretry?: () => void;
  }

  let { view, nav, start, onsave, onretry }: Props = $props();

  const shown = $derived(view.kind === "shown" ? view : undefined);
  const canChange = $derived(shown?.answer.can_change ?? false);

  // The edits start again from each answer the engine gives (the table as it stands after a save).
  let edits = $state<Edits>({});
  let seen: FieldsAnswer | undefined;
  $effect(() => {
    const answer = shown?.answer;
    if (answer && answer !== seen) {
      edits = seen === undefined && start ? { ...start } : {};
      seen = answer;
    }
  });
  const changes = $derived(shown ? changesOf(shown.answer, edits) : []);

  let previewing = $state("");
  const previewRow = $derived(shown?.answer.rows.find((row) => rowKey(row) === previewing) ?? shown?.answer.rows[0]);
  const previewForm = $derived(shown && previewRow ? formOf(shown.answer, previewRow, edits) : undefined);

  let confirmOpen = $state(false);
  let pending = $state<FieldChange[]>([]);

  const ASKS: Ask[] = ["required", "asked", "not_asked"];

  function rowOf(key: string): FieldsRow | undefined {
    return shown?.answer.rows.find((row) => rowKey(row) === key);
  }

  function choices(answer: FieldsAnswer, row: FieldsRow, field: AccountField) {
    const own = ASKS.map((ask) => ({ value: ask, label: askText(ask) }));
    if (!row.plan) return own;
    const customers = answer.rows.find((each) => each.kind === "customer" && !each.plan);
    const theirs = customers ? asksWith(answer, customers, field, edits) : "required";
    return [{ value: "", label: t.asCustomers(askText(theirs)) }, ...own];
  }

  function edit(row: FieldsRow, field: AccountField, value: string) {
    edits = { ...edits, [cellKey(row, field)]: value === "" ? null : (value as Ask) };
  }

  /** Why the cells of `field` are locked, once each. */
  function reasons(answer: FieldsAnswer, field: AccountField) {
    const found = answer.rows.map((row) => cellOf(row, field)?.locked).filter((why) => why !== null && why !== undefined);
    return [...new Set(found)];
  }

  function review() {
    pending = changes;
    confirmOpen = true;
  }

  function confirm() {
    onsave?.(pending);
    confirmOpen = false;
  }
</script>

{#snippet refusal(error: ApiError, title: string)}
  <Notice tone="danger" title={t.refusals[error.code]?.title ?? title} live>
    {error.message}
    {#snippet next()}
      {#if onretry && error.code === "issuer_unavailable"}<Button onclick={onretry}>{t.retry}</Button>{/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet help()}
  {#each t.help as line, index (index)}<p class="help">{line}</p>{/each}
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} helpLabel={t.how} {help}>
  {#if view.kind === "loading"}
    <p class="note" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error, t.refusedTitle)}
  {:else}
    {@const answer = view.answer}
    {#if view.error}
      {@render refusal(view.error, t.changeRefused)}
    {:else if view.saved}
      <Notice tone="success" title={t.saved(view.saved)} live />
    {/if}
    {#if !canChange}
      <Notice tone="info" title={t.viewOnly.title}>{t.viewOnly.body}</Notice>
    {/if}

    <Card title={t.table.title} headingLevel={2}>
      <Table
        caption={t.table.caption}
        captionHidden
        narrow="cards"
        columns={[{ key: "field", label: t.table.field, rowHeader: true }, ...answer.rows.map((row) => ({ key: rowKey(row), label: rowText(row) }))]}
        rows={FIELDS}
        rowKey={(field) => field}
      >
        {#snippet cell(field, key)}
          {#if key === "field"}
            <span class="field">{fieldText(field)}</span>
            {#each reasons(answer, field) as why (why)}<span class="why" aria-label={t.whyLabel(fieldText(field))}>{t.why[why]}</span>{/each}
          {:else}
            {@const row = rowOf(key)}
            {@const one = row ? cellOf(row, field) : undefined}
            {#if row && one?.locked}
              <span class="locked"><Badge>{askText(one.asks)}</Badge><span class="small">{t.table.locked}</span></span>
            {:else if row}
              <Select
                labelHidden
                label={t.table.cellLabel(fieldText(field), rowText(row))}
                options={choices(answer, row, field)}
                value={setTo(row, field, edits) ?? ""}
                disabled={!canChange || view.saving}
                onchange={(event: Event) => edit(row, field, (event.currentTarget as HTMLSelectElement).value)}
              />
            {/if}
          {/if}
        {/snippet}
      </Table>
      {#if canChange}
        <div class="actions">
          <Badge tone={changes.length > 0 ? "pending" : "neutral"}>{changes.length > 0 ? t.actions.count(changes.length) : t.actions.none}</Badge>
          <Button tone="accent" emphasis="solid" busy={view.saving} disabled={changes.length === 0} onclick={review}>{t.actions.review}</Button>
          <Button emphasis="quiet" disabled={changes.length === 0 || view.saving} onclick={() => (edits = {})}>{t.actions.discard}</Button>
        </div>
      {/if}
    </Card>

    <Card title={t.preview.title} description={t.preview.about} headingLevel={2}>
      <div class="preview">
        <Select
          label={t.preview.choose}
          width="fit"
          options={answer.rows.map((row) => ({ value: rowKey(row), label: rowText(row) }))}
          value={previewRow ? rowKey(previewRow) : ""}
          onchange={(event: Event) => (previewing = (event.currentTarget as HTMLSelectElement).value)}
        />
        {#if previewRow && previewForm}
          <ul class="form" aria-label={rowText(previewRow)}>
            {#each previewForm.asked as each (each.field)}
              <li>
                <span class="field">{fieldText(each.field)}</span>
                <Badge tone={each.ask === "required" ? "accent" : "neutral"}>{each.ask === "required" ? t.preview.required : t.preview.optional}</Badge>
                {#if each.field === "age"}<span class="small">{t.preview.age(previewRow.age)}</span>{/if}
              </li>
            {/each}
            <li><span class="field">{t.preview.password}</span><Badge tone="accent">{t.preview.required}</Badge></li>
          </ul>
          <p class="note">{previewForm.hidden.length > 0 ? t.preview.notAsked(previewForm.hidden.map(fieldText).join(", ")) : t.preview.nothingHidden}</p>
        {/if}
      </div>
    </Card>

    <Card title={t.history.title} headingLevel={2}>
      <Timeline items={answer.changes} key={(change) => `${change.at}-${change.kind}-${change.plan ?? ""}-${change.field}`} label={t.history.label}>
        {#snippet item(change)}
          <p class="line">{historyText(answer, change)}</p>
          <p class="note">{t.history.by(change.by, change.you)} · {t.time(change.at)}</p>
        {/snippet}
        {#snippet empty()}
          <p class="note">{t.history.empty}</p>
        {/snippet}
      </Timeline>
    </Card>
  {/if}
</PageShell>

<Dialog bind:open={confirmOpen} title={t.confirm.title} description={t.confirm.description} closeLabel={t.confirm.close}>
  {#if shown}
    <ul class="changes" aria-label={t.confirm.label}>
      {#each pending as change (`${change.kind}:${change.plan ?? ""}/${change.field}`)}<li>{changeText(shown.answer, change)}</li>{/each}
    </ul>
  {/if}
  {#snippet actions()}
    <Button onclick={() => (confirmOpen = false)}>{t.confirm.cancel}</Button>
    <Button tone="accent" emphasis="solid" onclick={confirm}>{t.confirm.confirm}</Button>
  {/snippet}
</Dialog>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  .note,
  .line {
    margin: 0;
  }

  .note,
  .small,
  .why {
    color: var(--cl-color-fg-muted);
  }

  .small,
  .why {
    font: var(--cl-type-small);
  }

  /* A field's name, and under it why its locked cells are locked. */
  .field {
    font: var(--cl-type-label);
  }

  .why {
    display: block;
    max-inline-size: 36ch;
    white-space: normal;
  }

  .locked {
    display: inline-flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
    align-items: baseline;
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-s);
    align-items: center;
    margin-block-start: var(--cl-space-s);
  }

  .preview {
    display: grid;
    gap: var(--cl-space-s);
  }

  .form,
  .changes {
    display: grid;
    gap: var(--cl-space-2xs);
    margin: 0;
    padding-inline-start: var(--cl-space-m);
  }

  .form li {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
    align-items: baseline;
  }
</style>
