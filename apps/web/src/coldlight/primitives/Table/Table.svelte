<!-- Table: a semantic data table built from records: column headers (a header snippet may make each a sort button; aria-sort says how it is sorted), an optional row header, chosen rows drawn as chosen, a header that stays while long rows scroll, and on a narrow container rows that become cards. Its variants are in Table.variants.ts. -->
<script lang="ts" generics="T">
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";
  import { meta, type Column, type TableDensity, type TableHeader, type TableNarrow } from "./Table.variants.ts";

  interface Props extends Omit<HTMLAttributes<HTMLDivElement>, "children"> {
    caption: string;
    captionHidden?: boolean;
    columns: Column[];
    rows: T[];
    rowKey: (row: T) => string;
    cell: Snippet<[T, string]>;
    header?: Snippet<[Column]>;
    selected?: (row: T) => boolean;
    empty?: Snippet;
    density?: TableDensity;
    sticky?: TableHeader;
    narrow?: TableNarrow;
  }

  let {
    caption,
    captionHidden = false,
    columns,
    rows,
    rowKey,
    cell,
    header,
    selected,
    empty,
    density = meta.variants.density.default,
    sticky = meta.variants.header.default,
    narrow = meta.variants.narrow.default,
    ...rest
  }: Props = $props();

  // As cards, the rows are no longer laid out as a table, which some browsers take to mean they are
  // no longer one: the roles say so again.
  const cards = $derived(narrow === "cards");
</script>

<div class="frame" data-narrow={narrow}>
  <!-- A table wider than the screen scrolls inside this region; tabindex lets a keyboard scroll it
       (the WAI pattern for a scrollable region, which Svelte's heuristic cannot tell from a static one). -->
  <!-- svelte-ignore a11y_no_noninteractive_tabindex -->
  <div {...rest} class="table" role="region" aria-label={caption} tabindex="0" data-density={density} data-header={sticky}>
    <table role={cards ? "table" : undefined}>
      <caption class:hidden={captionHidden}>{caption}</caption>
      <thead role={cards ? "rowgroup" : undefined}>
        <tr role={cards ? "row" : undefined}>
          {#each columns as column (column.key)}
            <th scope="col" role={cards ? "columnheader" : undefined} data-align={column.align ?? "start"} aria-sort={column.sort}>{#if header}{@render header(column)}{:else if column.labelHidden}<span class="hidden">{column.label}</span>{:else}{column.label}{/if}</th>
          {/each}
        </tr>
      </thead>
      <tbody role={cards ? "rowgroup" : undefined}>
        {#each rows as row (rowKey(row))}
          <tr role={cards ? "row" : undefined} data-selected={selected?.(row) || undefined}>
            {#each columns as column (column.key)}
              {#if column.rowHeader}
                <th scope="row" role={cards ? "rowheader" : undefined} class="row-header" data-align={column.align ?? "start"} data-card={column.card ?? "field"}>{@render cell(row, column.key)}</th>
              {:else}
                {@const labelled = cards && (column.card ?? "field") === "field"}
                <td role={cards ? "cell" : undefined} data-align={column.align ?? "start"} data-card={column.card ?? "field"}>{#if labelled}<span class="cell-label" aria-hidden="true">{column.label}</span>{/if}<span class="cell-value">{@render cell(row, column.key)}</span></td>
              {/if}
            {/each}
          </tr>
        {:else}
          {#if empty}
            <tr role={cards ? "row" : undefined}>
              <td role={cards ? "cell" : undefined} class="empty" colspan={columns.length}>{@render empty()}</td>
            </tr>
          {/if}
        {/each}
      </tbody>
    </table>
  </div>
</div>

<style>
  /* The region holds whatever is hidden from sight in it, so nothing reaches past its scroll. */
  .table {
    position: relative;
    max-inline-size: 100%;
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-bg-surface);
  }

  .table[data-density="comfortable"] {
    --cell-block: var(--cl-space-xs);
    --cell-inline: var(--cl-space-s);
  }

  .table[data-density="compact"] {
    --cell-block: var(--cl-space-3xs);
    --cell-inline: var(--cl-space-xs);
  }

  table {
    inline-size: 100%;
    border-collapse: collapse;
    font: var(--cl-type-body);
  }

  caption {
    padding: var(--cl-space-xs) var(--cl-space-s);
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
    text-align: start;
  }

  /* Hidden from sight, not from screen readers: a caption, or a column's name. */
  caption.hidden,
  th .hidden {
    position: absolute;
    inline-size: 1ch;
    block-size: 1ch;
    padding: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  th,
  td {
    padding: var(--cell-block) var(--cell-inline);
    border-block-end: var(--cl-line-thin) solid var(--cl-color-border-default);
    text-align: start;
    vertical-align: baseline;
  }

  th {
    background: var(--cl-color-bg-soft);
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-label);
    white-space: nowrap;
  }

  [data-align="end"] {
    text-align: end;
    font-variant-numeric: tabular-nums;
  }

  tbody tr:last-child > :is(td, th) {
    border-block-end: 0;
  }

  .row-header {
    background: none;
    color: var(--cl-color-fg-default);
    font: var(--cl-type-body);
    white-space: normal;
  }

  /* The row the keyboard is in is lit as well as its control, so focus is seen in its row. */
  tbody tr:focus-within > :is(td, th) {
    background: var(--cl-color-bg-soft);
  }

  /* A chosen row, in the accent's quiet ground; its box says so in words. */
  tr[data-selected] > :is(td, th) {
    background: var(--cl-color-accent-subtle);
  }

  .cell-label {
    display: none;
  }

  /* A header that stays: the rows scroll inside the region, under it, and the region is never taller
     than most of the screen. */
  .table[data-header="static"] {
    overflow-x: auto;
  }

  .table[data-header="sticky"] {
    max-block-size: var(--cl-size-region);
    overflow: auto;
    overscroll-behavior: contain;
  }

  .table[data-header="sticky"] thead th {
    position: sticky;
    inset-block-start: 0;
    z-index: var(--cl-layer-sticky);
  }

  /* Narrow: a table wider than its container scrolls sideways inside it, or its rows become cards.
     The frame is what is measured, so the region inside it can change. */
  .frame {
    min-inline-size: 0;
  }

  .frame[data-narrow="scroll"] .table {
    overflow-x: auto;
  }

  .frame[data-narrow="cards"] {
    container-type: inline-size;
  }

  @container (inline-size < 60ch) {
    /* Each row a card in the table's own surface, one under the other: its header the card's title,
       every other cell its label and its value. */
    .frame[data-narrow="cards"] table,
    .frame[data-narrow="cards"] tbody {
      display: block;
    }

    /* The header row becomes a bar of what can be done to every card (sort by a column, choose
       them all); a header with nothing to press stays for screen readers, unseen. */
    .frame[data-narrow="cards"] thead {
      display: block;
    }

    .frame[data-narrow="cards"] thead tr {
      display: flex;
      flex-wrap: wrap;
      align-items: center;
      gap: 0 var(--cl-space-s);
      padding-inline: var(--cl-space-s);
      border-block-end: var(--cl-line-thin) solid var(--cl-color-border-default);
      background: var(--cl-color-bg-soft);
    }

    .frame[data-narrow="cards"] thead th {
      padding: 0;
      border: 0;
    }

    .frame[data-narrow="cards"] thead:not(:has(button, input, select, a)),
    .frame[data-narrow="cards"] thead th:not(:has(button, input, select, a)) {
      position: absolute;
      inline-size: 1ch;
      block-size: 1ch;
      overflow: hidden;
      clip-path: inset(50%);
      white-space: nowrap;
    }

    .frame[data-narrow="cards"] tbody tr {
      display: grid;
      grid-template-columns: auto minmax(0, 1fr);
      gap: var(--cl-space-2xs);
      padding: var(--cl-space-xs) var(--cl-space-s);
      border-block-end: var(--cl-line-thin) solid var(--cl-color-border-default);
    }

    .frame[data-narrow="cards"] tbody tr:last-child {
      border-block-end: 0;
    }

    .frame[data-narrow="cards"] tbody tr:focus-within {
      background: var(--cl-color-bg-soft);
    }

    .frame[data-narrow="cards"] tbody tr[data-selected] {
      background: var(--cl-color-accent-subtle);
    }

    .frame[data-narrow="cards"] tbody :is(td, th) {
      display: grid;
      grid-template-columns: minmax(10ch, 1fr) minmax(0, 2fr);
      gap: var(--cl-space-2xs);
      align-items: baseline;
      padding: 0;
      border: 0;
      grid-column: 1 / -1;
      background: none;
      text-align: start;
    }

    .frame[data-narrow="cards"] tbody :is(.row-header, [data-card="bare"], .empty) {
      grid-template-columns: minmax(0, 1fr);
    }

    .frame[data-narrow="cards"] tbody .row-header {
      font: var(--cl-type-label);
    }

    /* A box that chooses the row stands at the start of its title's line. */
    .frame[data-narrow="cards"] tbody [data-card="bare"]:first-child {
      grid-column: 1;
      align-self: center;
    }

    .frame[data-narrow="cards"] tbody [data-card="bare"]:first-child + .row-header {
      grid-column: 2;
      align-self: center;
    }

    .frame[data-narrow="cards"] .cell-label {
      display: block;
      color: var(--cl-color-fg-muted);
      font: var(--cl-type-small);
    }

    .frame[data-narrow="cards"] [data-card="hidden"] {
      display: none;
    }

    .frame[data-narrow="cards"] .table {
      max-block-size: none;
      overflow: visible;
    }
  }

  .empty {
    padding: var(--cl-space-l) var(--cl-space-s);
    color: var(--cl-color-fg-muted);
    text-align: center;
  }
</style>
