<!-- ContentView: Cloud Admin › Content, one tab (Posts, Guides, Help, Videos). The list of the tab's items (search, filter by state, each row opening its form) with how many are on the site; New for each kind the tab holds; an open item in its form (ItemForm) with its changes. Staff without content:manage see everything and change nothing; a hub that keeps nothing says so. Draws only: the page reads and writes. -->
<script lang="ts">
  import type { ContentAnswer, ContentRef, ContentRow, Item, Kind } from "../../../../../api/generated/content.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import DataTable from "#coldlight/primitives/DataTable/DataTable.svelte";
  import type { DataChip, DataColumn } from "#coldlight/primitives/DataTable/DataTable.variants.ts";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { words as t } from "./content.ts";
  import ItemForm from "./ItemForm.svelte";
  import { KINDS, blank, rowsOf, type ContentState, type Draft, type Tab } from "./state.ts";

  interface Props {
    tab: Tab;
    view: ContentState;
    nav?: PageNav;
    onopen?: (draft: Draft) => void;
    onclose?: () => void;
    onsave?: (draft: Draft) => void;
    onpreview?: (item: Item) => void;
    onpublish?: (target: ContentRef, at: string | null) => void;
    onunpublish?: (target: ContentRef) => void;
    ondelete?: (target: ContentRef) => void;
    onrestore?: (target: ContentRef) => void;
    onvideo?: (target: ContentRef) => void;
    onretry?: () => void;
  }

  let { tab, view, nav, onopen, onclose, onsave, onpreview, onpublish, onunpublish, ondelete, onrestore, onvideo, onretry }: Props = $props();

  const page = $derived(t.tabs[tab]);
  const answer = $derived<ContentAnswer | undefined>(view.kind === "shown" ? view.answer : undefined);
  const rows = $derived(answer ? rowsOf(answer, tab) : []);
  const live = $derived(rows.filter((row) => row.live).length);
  const open = $derived(view.kind === "shown" ? view.open : undefined);
  const mayChange = $derived(answer !== undefined && answer.can_change && answer.stored);

  const refOf = (row: ContentRow): ContentRef => ({ section: row.section, slug: row.item.slug });
  const keyOf = (row: ContentRow) => `${row.section}/${row.item.slug}`;
  const stateOf = (row: ContentRow) => (row.removed ? t.hidden : t.status[row.status]);
  const toneOf = (row: ContentRow) => (row.removed ? "danger" : row.live ? "success" : row.status === "scheduled" ? "pending" : "neutral");

  const columns: DataColumn<ContentRow>[] = $derived([
    { key: "title", label: t.table.columns.title, value: (row) => row.item.title, primary: true, text: (row) => row.item.title },
    { key: "kind", label: t.table.columns.kind, value: (row) => t.kinds[row.item.kind], card: "field" },
    { key: "status", label: t.table.columns.status, value: (row) => stateOf(row), render: statusCell, search: false },
    { key: "updated", label: t.table.columns.updated, value: (row) => row.updated_at, text: (row) => t.time(row.updated_at), align: "end", search: false },
  ]);

  const chips: DataChip<ContentRow>[] = [
    { key: "draft", label: t.table.chips.draft, group: "state", test: (row) => row.status === "draft" },
    { key: "scheduled", label: t.table.chips.scheduled, group: "state", test: (row) => row.status === "scheduled" },
    { key: "published", label: t.table.chips.published, group: "state", test: (row) => row.status === "published" },
  ];

  const start = (kind: Kind) => onopen?.({ item: blank(kind), was: null });
  const edit = (row: ContentRow) => onopen?.({ item: $state.snapshot(row.item) as Item, was: refOf(row) });
  const openRow = $derived(open?.was ? rows.find((row) => row.section === open.was?.section && row.item.slug === open.was?.slug) : undefined);
</script>

{#snippet statusCell(row: ContentRow)}
  <span class="state">
    <Badge tone={toneOf(row)}>{stateOf(row)}</Badge>
    {#if row.status === "scheduled" && row.publish_at !== null}<small>{t.scheduledFor(t.time(row.publish_at))}</small>{/if}
    {#if row.origin !== "hub"}<small>{t.origin[row.origin]}</small>{/if}
  </span>
{/snippet}

<PageShell title={page.title} summary={page.summary} {nav} helpLabel={t.how}>
  {#snippet status()}
    {#if answer}<Badge tone={live > 0 ? "success" : "neutral"}>{t.count(live, rows.length)}</Badge>{/if}
  {/snippet}
  {#snippet action()}
    {#if mayChange && !open}
      <span class="new">
        {#each KINDS[tab] as kind, index (kind)}
          <Button tone={index === 0 ? "accent" : "neutral"} emphasis={index === 0 ? "solid" : "outline"} onclick={() => start(kind)}>{t.newOf[kind]}</Button>
        {/each}
      </span>
    {/if}
  {/snippet}
  {#snippet help()}
    {#each t.help as line (line)}<p>{line}</p>{/each}
  {/snippet}

  {#if view.kind === "loading"}
    <DataTable caption={t.table.caption} {columns} rows={[]} rowKey={keyOf} words={t.table.words} state="loading" />
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={t.refusedTitle} live>
      {view.error.message}
      {#snippet next()}<Button onclick={() => onretry?.()}>{t.retry}</Button>{/snippet}
    </Notice>
  {:else if answer}
    {#if !answer.stored}
      <Notice tone="info" title={t.notStored.title}>{t.notStored.body}</Notice>
    {:else if !answer.can_change}
      <Notice tone="info" title={t.viewOnly.title}>{t.viewOnly.body}</Notice>
    {/if}
    {#if open}
      {#key `${open.was?.section ?? "new"}/${open.was?.slug ?? open.item.kind}`}
        <ItemForm
          {answer}
          draft={open}
          row={openRow}
          preview={view.kind === "shown" ? view.preview : undefined}
          drawing={view.kind === "shown" && view.drawing === true}
          busy={view.kind === "shown" ? view.busy : undefined}
          done={view.kind === "shown" ? view.done : undefined}
          error={view.kind === "shown" ? view.error : undefined}
          kinds={KINDS[tab]}
          {mayChange}
          {onclose}
          {onsave}
          {onpreview}
          {onpublish}
          {onunpublish}
          {ondelete}
          {onrestore}
          {onvideo}
        />
      {/key}
    {:else}
      {#if view.kind === "shown" && view.done}
        <Notice tone="success" title={t.form.recorded} live>{view.done.recorded}</Notice>
      {/if}
      <DataTable caption={t.table.caption} {columns} {rows} rowKey={keyOf} words={t.table.words} {chips} onopen={edit}>
        {#snippet empty()}
          <div class="empty">
            <p><strong>{page.empty.title}</strong></p>
            <p>{page.empty.body}</p>
            {#if mayChange}<Button tone="accent" emphasis="solid" onclick={() => start(KINDS[tab][0] ?? "post")}>{t.newOf[KINDS[tab][0] ?? "post"]}</Button>{/if}
          </div>
        {/snippet}
      </DataTable>
    {/if}
  {/if}
</PageShell>

<style>
  .new {
    display: inline-flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
  }

  .state {
    display: inline-flex;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs) var(--cl-space-2xs);
    align-items: center;
  }

  .state small {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .empty {
    display: grid;
    gap: var(--cl-space-2xs);
    justify-items: start;
  }

  .empty p {
    margin: 0;
  }
</style>
