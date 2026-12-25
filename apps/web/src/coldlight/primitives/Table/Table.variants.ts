import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Table",
  level: "primitive",
  summary: "A semantic data table: rows of the same kind of record, compared column by column.",
  use: "Records a person scans and compares: machines, tokens, grants, audit lines. On a narrow screen it scrolls sideways inside itself, or its rows become cards.",
  avoid:
    "Records a person sorts, filters, pages through, chooses or opens: use DataTable, which is built on it. A handful of records each read on its own: use List or Card. Laying out a page: use grid, never a table.",
  variants: {
    density: {
      description: "How much room each row has.",
      default: "comfortable",
      values: {
        comfortable: "Room to read: the default for most tables.",
        compact: "More rows on the screen: long logs and audit trails that are scanned rather than read.",
      },
    },
    header: {
      description: "Whether the column headers stay while the rows scroll (the sticky prop).",
      default: "static",
      values: {
        static: "The headers scroll away with the rows: a short table on the page.",
        sticky: "The rows scroll inside the table, never taller than most of the screen, under headers that stay: a long list.",
      },
    },
    narrow: {
      description: "What it does in a container too narrow for its columns.",
      default: "scroll",
      values: {
        scroll: "It scrolls sideways inside itself: a few rows compared column by column.",
        cards: "Under 60 characters wide each row becomes a card: its row header as the title, then each cell with its column's label (a phone); what can be pressed in the header (sorting, choosing) stays as a bar above them.",
      },
    },
  },
  props: [
    { name: "caption", type: "string", required: true, description: "What the table holds. It names the table and its scrolling region." },
    { name: "captionHidden", type: "boolean", description: "Hide the caption visually when a heading beside the table already says the same; screen readers still hear it." },
    {
      name: "columns",
      type: "Array<{ key: string; label: string; align?: 'start' | 'end'; labelHidden?: boolean; rowHeader?: boolean; sort?: 'ascending' | 'descending' | 'none'; card?: 'field' | 'bare' | 'hidden' }>",
      required: true,
      description:
        "The columns, in order. Numbers align to the end. labelHidden hides a column's name from sight and keeps it for screen readers, so no header is empty (a column of each row's buttons); rowHeader makes its cells the row's header (the card's title on a narrow screen); sort, on a column that can be sorted, says how it is sorted now; card says how a cell shows on a card: with its label (field), alone (bare: a box, the actions) or not at all (hidden).",
    },
    { name: "rows", type: "T[]", required: true, description: "The records, one per row." },
    { name: "rowKey", type: "(row: T) => string", required: true, description: "A stable, unique key for a record, such as its id." },
    { name: "cell", type: "Snippet<[T, string]>", required: true, description: "Renders one cell, given the record and the column key." },
    { name: "header", type: "Snippet<[Column]>", description: "Renders one column header's content (a button that sorts by it); the column's label unless given." },
    { name: "selected", type: "(row: T) => boolean", description: "Which records are chosen: their rows are drawn in the accent's quiet ground. Say it in words too (a ticked box)." },
    { name: "empty", type: "Snippet", description: "The empty state, shown in one full-width row when there are no records: what is missing and what to do." },
    { name: "density", type: "'comfortable' | 'compact'", description: "See the density variants." },
    { name: "sticky", type: "'static' | 'sticky'", description: "See the header variants." },
    { name: "narrow", type: "'scroll' | 'cards'", description: "See the narrow variants." },
  ],
  a11y: "A native <table> with a <caption> and column headers (th scope=col). It sits in a region named by the caption that can be focused (tabindex=0), so a keyboard can scroll a table wider than the screen. A row header is th scope=row; a sorted column's header carries aria-sort. As cards the rows keep their table roles (role=table, row, cell, set again because some browsers drop them when a table is not laid out as one), the header row becomes a bar of what can be pressed in it (sort by a column, choose every row) and the rest of it stays for screen readers unseen, and each card's labels are hidden from them, since the headers already name each cell.",
  example: '<Table caption={t.machines} {columns} rows={machines} rowKey={(m) => m.id}>{#snippet cell(m, key)}{m[key]}{/snippet}</Table>',
} as const satisfies ComponentMeta;

export type TableDensity = keyof typeof meta.variants.density.values;
export type TableHeader = keyof typeof meta.variants.header.values;
export type TableNarrow = keyof typeof meta.variants.narrow.values;

export interface Column {
  key: string;
  label: string;
  align?: "start" | "end";
  /** Its name heard by screen readers, not shown: a column of each row's buttons. */
  labelHidden?: boolean;
  /** Its cells are the row's header (th scope=row): what names the record. */
  rowHeader?: boolean;
  /** How it is sorted now, on a column that can be sorted (aria-sort). */
  sort?: "ascending" | "descending" | "none";
  /** How its cell shows when the row is a card: with its label, alone, or not at all. */
  card?: "field" | "bare" | "hidden";
}
