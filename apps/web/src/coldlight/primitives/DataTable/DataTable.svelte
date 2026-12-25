<!-- DataTable: a list of records a person works through, on Table. A search, chips that narrow it (each with the count it keeps), the saved views and saving this one; how many rows are shown; the chosen rows and what can be done with them; the table, its sortable headers as buttons, its primary column's words opening a row's detail, each row's box; the pages. Its rows are worked out by rows.ts from the view, plain data the caller keeps. On a phone the rows are cards. What it is for is in DataTable.variants.ts. -->
<script lang="ts" generics="T">
  import { ArrowDown, ArrowUp, ArrowUpDown } from "@lucide/svelte";
  import type { Snippet } from "svelte";
  import type { Attachment } from "svelte/attachments";
  import Button from "../Button/Button.svelte";
  import Checkbox from "../Checkbox/Checkbox.svelte";
  import Field from "../Field/Field.svelte";
  import Icon from "../Icon/Icon.svelte";
  import Select from "../Select/Select.svelte";
  import Table from "../Table/Table.svelte";
  import type { Column, TableDensity, TableHeader } from "../Table/Table.variants.ts";
  import {
    meta,
    type DataChip,
    type DataColumn,
    type DataTableState,
    type DataTableView,
    type DataTableWords,
    type SavedView,
  } from "./DataTable.variants.ts";
  import { chipCounts, emptyView, nextSort, pageOf, rowStep, sameView, shownRows, textOf } from "./rows.ts";

  interface Props {
    caption: string;
    columns: DataColumn<T>[];
    rows: T[];
    rowKey: (row: T) => string;
    words: DataTableWords;
    chips?: DataChip<T>[];
    view?: DataTableView;
    views?: SavedView[];
    onsave?: (view: DataTableView) => void;
    pageSize?: number;
    page?: number;
    selectable?: boolean;
    selected?: string[];
    selectLabel?: (row: T) => string;
    bulk?: Snippet<[string[]]>;
    onopen?: (row: T) => void;
    empty?: Snippet;
    state?: DataTableState;
    density?: TableDensity;
    sticky?: TableHeader;
  }

  let {
    caption,
    columns,
    rows,
    rowKey,
    words,
    chips = [],
    view = $bindable(emptyView()),
    views = [],
    onsave,
    pageSize = 25,
    page = $bindable(1),
    selectable = false,
    selected = $bindable([]),
    selectLabel,
    bulk,
    onopen,
    empty,
    state = meta.variants.state.default,
    density,
    sticky = "sticky",
  }: Props = $props();

  /** The key of the column of boxes that choose rows; no column of the caller's is named so. */
  const CHOOSE = "\u0000choose";

  const shown = $derived(shownRows(rows, columns, chips, view));
  const counts = $derived(chipCounts(rows, columns, chips, view));
  const current = $derived(pageOf(shown, page, pageSize));
  const pageKeys = $derived(current.rows.map(rowKey));
  const chosenHere = $derived(pageKeys.filter((key) => selected.includes(key)).length);
  const narrowed = $derived(view.query.trim() !== "" || view.chips.length > 0);
  const savedId = $derived(views.find((saved) => sameView(saved.view, view))?.id ?? "");
  const byKey = $derived(new Map(columns.map((column) => [column.key, column])));
  const loading = $derived(state === "loading");

  const tableColumns = $derived<Column[]>([
    ...(selectable ? [{ key: CHOOSE, label: words.selectAll ?? "", card: "bare" as const }] : []),
    ...columns.map((column) => ({
      key: column.key,
      label: column.label,
      align: column.align,
      rowHeader: column.primary,
      card: column.card,
      sort: column.sort === false ? undefined : view.sort?.key === column.key ? view.sort.direction : ("none" as const),
    })),
  ]);

  // The page never runs past the last one when the rows shown get fewer.
  $effect(() => {
    if (!loading && page !== current.page) page = current.page;
  });

  /** Shows another view, from its first page. */
  function show(next: DataTableView) {
    view = next;
    page = 1;
  }

  function toggleChip(key: string) {
    show({ ...view, chips: view.chips.includes(key) ? view.chips.filter((on) => on !== key) : [...view.chips, key] });
  }

  function pick(id: string) {
    const saved = views.find((each) => each.id === id);
    if (saved) show({ query: saved.view.query, chips: [...saved.view.chips], sort: saved.view.sort ? { ...saved.view.sort } : null });
  }

  function choosePage(on: boolean) {
    selected = on ? [...new Set([...selected, ...pageKeys])] : selected.filter((key) => !pageKeys.includes(key));
  }

  function chooseRow(key: string, on: boolean) {
    selected = on ? [...new Set([...selected, key])] : selected.filter((each) => each !== key);
  }

  // Up and down move the keyboard from row to row: from a control in a row to the one in the same
  // column of the next or previous row (its box, the words that open it, an action), as a person
  // scans a list. Tab still goes through every control in reading order. The listener is on the
  // list, for every control in it; the table keeps its own semantics (no grid role to learn).
  const rowKeys: Attachment<HTMLElement> = (list) => {
    const onkeydown = (event: KeyboardEvent) => {
      if (event.key !== "ArrowDown" && event.key !== "ArrowUp") return;
      const target = event.target as HTMLElement;
      const cell = target.closest("tbody td, tbody th");
      const row = cell?.parentElement;
      if (!cell || !row || target.matches("select, textarea, input:not([type=checkbox])")) return;
      const rowsShown = [...list.querySelectorAll("tbody tr")];
      const next = rowStep(event.key, rowsShown.indexOf(row), rowsShown.length);
      if (next === undefined) return;
      const column = [...row.children].indexOf(cell);
      const there = rowsShown[next]?.children[column]?.querySelector<HTMLElement>("button, input, a[href], select, [tabindex]");
      if (!there) return;
      event.preventDefault();
      there.focus();
    };
    list.addEventListener("keydown", onkeydown);
    return () => list.removeEventListener("keydown", onkeydown);
  };

  const sortIcon = (column: Column) => (column.sort === "ascending" ? ArrowUp : column.sort === "descending" ? ArrowDown : ArrowUpDown);
</script>

{#snippet head(column: Column)}
  {#if column.key === CHOOSE}
    <Checkbox
      label={words.selectAll ?? ""}
      words="hidden"
      checked={pageKeys.length > 0 && chosenHere === pageKeys.length}
      indeterminate={chosenHere > 0 && chosenHere < pageKeys.length}
      disabled={loading || pageKeys.length === 0}
      onchange={choosePage}
    />
  {:else if column.sort}
    <button type="button" class="sort" disabled={loading} onclick={() => show({ ...view, sort: nextSort(view.sort, column.key) })}>
      <span>{column.label}</span><Icon of={sortIcon(column)} />
    </button>
  {:else}
    {column.label}
  {/if}
{/snippet}

{#snippet cell(row: T, key: string)}
  {@const column = byKey.get(key)}
  {#if key === CHOOSE}
    <Checkbox label={selectLabel?.(row) ?? ""} words="hidden" checked={selected.includes(rowKey(row))} onchange={(on) => chooseRow(rowKey(row), on)} />
  {:else if column?.primary && onopen}
    <span class="primary">
      <button type="button" class="open" onclick={() => onopen(row)}>{textOf(column, row)}</button>
      {#if column.render}{@render column.render(row)}{/if}
    </span>
  {:else if column?.render}
    {@render column.render(row)}
  {:else if column}
    {textOf(column, row)}
  {/if}
{/snippet}

{#snippet none()}
  {#if loading}
    <span class="bones" aria-hidden="true">
      {#each [0, 1, 2, 3, 4] as line (line)}<span class="bone"></span>{/each}
    </span>
  {:else if rows.length === 0}
    {#if empty}{@render empty()}{/if}
  {:else}
    <span class="no-match">
      <span>{words.noMatch}</span>
      <Button onclick={() => show({ ...view, query: "", chips: [] })}>{words.clear}</Button>
    </span>
  {/if}
{/snippet}

<div class="data-table" data-state={state} {@attach rowKeys}>
  <div class="tools">
    <div class="search">
      <Field
        type="search"
        label={words.search}
        hint={words.searchHint}
        value={view.query}
        autocomplete="off"
        disabled={loading}
        oninput={(event) => show({ ...view, query: event.currentTarget.value })}
      />
    </div>
    {#if views.length > 0}
      <Select
        label={words.view ?? ""}
        width="fit"
        options={[...views.map((saved) => ({ value: saved.id, label: saved.label })), ...(savedId === "" ? [{ value: "", label: words.custom ?? "" }] : [])]}
        value={savedId}
        disabled={loading}
        onchange={(event) => pick(event.currentTarget.value)}
      />
    {/if}
    {#if onsave && savedId === "" && !sameView(view, emptyView())}
      <Button onclick={() => onsave(view)}>{words.save}</Button>
    {/if}
  </div>

  {#if chips.length > 0}
    <div class="chips" role="group" aria-label={words.chips}>
      {#each chips as chip (chip.key)}
        <Button pressed={view.chips.includes(chip.key)} disabled={loading} onclick={() => toggleChip(chip.key)}>
          {chip.label} <span class="count">{loading ? "" : counts[chip.key]}</span>
        </Button>
      {/each}
      {#if narrowed}
        <Button emphasis="quiet" onclick={() => show({ ...view, query: "", chips: [] })}>{words.clear}</Button>
      {/if}
    </div>
  {/if}

  <p class="status" role="status">{loading ? words.loading : words.results(shown.length, rows.length)}</p>

  {#if selectable && selected.length > 0}
    <div class="chosen">
      <p class="chosen-count">{words.selected?.(selected.length)}</p>
      {#if bulk}<div class="bulk">{@render bulk(selected)}</div>{/if}
      <Button emphasis="quiet" onclick={() => (selected = [])}>{words.clearSelection}</Button>
    </div>
  {/if}

  <Table
    {caption}
    captionHidden
    columns={tableColumns}
    rows={loading ? [] : current.rows}
    {rowKey}
    {cell}
    header={head}
    selected={selectable ? (row) => selected.includes(rowKey(row)) : undefined}
    empty={none}
    {density}
    {sticky}
    narrow="cards"
    aria-busy={loading || undefined}
  />

  {#if !loading && current.pages > 1}
    <nav class="pages" aria-label={words.pages}>
      <Button disabled={current.page <= 1} onclick={() => (page = current.page - 1)}>{words.previous}</Button>
      <p class="where">{words.page(current.from, current.to, current.total)}</p>
      <Button disabled={current.page >= current.pages} onclick={() => (page = current.page + 1)}>{words.next}</Button>
    </nav>
  {/if}
</div>

<style>
  .data-table {
    display: grid;
    gap: var(--cl-space-s);
    min-inline-size: 0;
  }

  .tools {
    display: flex;
    flex-wrap: wrap;
    align-items: flex-end;
    gap: var(--cl-space-s);
  }

  .search {
    flex: 1 1 28ch;
    min-inline-size: 0;
  }

  .chips {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-2xs);
  }

  .count {
    margin-inline-start: var(--cl-space-2xs);
    font: var(--cl-type-small);
    font-variant-numeric: tabular-nums;
  }

  .status,
  .chosen-count,
  .where {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
    font-variant-numeric: tabular-nums;
  }

  /* The chosen rows: how many, and what can be done with them together. */
  .chosen {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-xs);
    padding: var(--cl-space-2xs) var(--cl-space-s);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-accent-subtle);
  }

  .chosen-count {
    color: var(--cl-color-fg-default);
    font: var(--cl-type-label);
  }

  .bulk {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
  }

  /* A header that sorts, and the words that open a row: text that answers a hand, at least 48 dp. */
  .sort,
  .open {
    display: inline-flex;
    align-items: center;
    gap: var(--cl-space-3xs);
    min-block-size: var(--cl-size-target);
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: start;
    cursor: pointer;
    transition: color var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .sort:disabled {
    cursor: progress;
  }

  .sort:hover:enabled {
    color: var(--cl-color-accent-fg-lit);
  }

  .primary {
    display: grid;
    justify-items: start;
  }

  .open {
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
    text-decoration: underline;
    text-decoration-color: var(--cl-color-border-default);
    text-underline-offset: var(--cl-space-3xs);
  }

  .open:hover {
    color: var(--cl-color-accent-fg-lit);
    text-decoration-color: currentcolor;
  }

  .no-match {
    display: grid;
    justify-items: center;
    gap: var(--cl-space-xs);
  }

  .pages {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--cl-space-s);
  }

  .data-table[data-state="ready"] .status {
    color: var(--cl-color-fg-muted);
  }

  /* Loading: the rows' shape under the real header, shimmering; still under reduced motion. */
  .data-table[data-state="loading"] .bones {
    display: grid;
    gap: var(--cl-space-s);
    justify-items: start;
  }

  .bone {
    display: block;
    inline-size: 100%;
    block-size: var(--cl-step-0);
    border-radius: var(--cl-radius-s);
    background: linear-gradient(to right, var(--cl-color-bg-soft) 30%, var(--cl-color-bg-surface) 50%, var(--cl-color-bg-soft) 70%);
    background-size: 300% 100%;
    animation: shimmer calc(var(--cl-duration-normal) * 8) linear infinite;
  }

  .bone:nth-child(even) {
    inline-size: 70%;
  }

  @keyframes shimmer {
    from {
      background-position: 100% 0;
    }

    to {
      background-position: 0 0;
    }
  }
</style>
