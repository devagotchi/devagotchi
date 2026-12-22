import type { Snippet } from "svelte";
import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "DataTable",
  level: "primitive",
  summary:
    "A list of records a person works through: search it, narrow it with chips, sort it by any column, page through it, choose rows to act on together, open one in its detail, and keep the view as data.",
  use: "Any list staff or a customer manages and comes back to: customers, sign-ups, invoices, machines, staff, audit lines. Columns are data: what each holds, how it reads, how it sorts and how it is drawn. On a phone its rows become cards. Open a row's detail in a Sheet beside the list (onopen).",
  avoid:
    "A short table read once, with nothing to sort or search: use Table. A handful of records each read on its own: use List or Card. A series over time: use LineChart.",
  variants: {
    state: {
      description: "Whether its rows are here yet.",
      default: "ready",
      values: {
        ready: "The rows, as its view shows them; with none at all, its empty state teaches what fills it (ui.md U22 Q15).",
        loading: "Still being read: its header and the shape of its rows, quietly shimmering, and busy to screen readers (ui.md U22 Q3).",
      },
    },
  },
  props: [
    { name: "caption", type: "string", required: true, description: "What the list holds (Customers); it names the table and its region." },
    {
      name: "columns",
      type: "DataColumn<T>[]",
      required: true,
      description:
        "Each column as data: key, label, value (what it holds, which sorts and is searched), text (how the value reads, when it is not the value in words), sort (false, or how two rows compare), render (a snippet that draws the cell), align, primary (the column that names the row: its row header, the card's title and the button that opens it), card (field, bare or hidden on a card) and search (false to leave it out of the search).",
    },
    { name: "rows", type: "T[]", required: true, description: "Every record, from the API." },
    { name: "rowKey", type: "(row: T) => string", required: true, description: "A stable, unique key for a record, such as its id; chosen rows are kept by it." },
    {
      name: "words",
      type: "DataTableWords",
      required: true,
      description:
        "Every word it says, from the screen's content.ts: the search's label and hint, the chips' group, clearing, no match, the results and page lines, previous and next, choosing all, how many are chosen, the views' label and saving one.",
    },
    { name: "chips", type: "Array<{ key: string; label: string; group?: string; test: (row: T) => boolean }>", description: "Filters a person turns on and off, each with the count it would keep. Chips of one group widen each other (Free or Pro); groups narrow each other (Pro and waiting)." },
    { name: "view", type: "{ query: string; chips: string[]; sort: { key: string; direction: 'ascending' | 'descending' } | null }", description: "What it shows: the search, the chips on and the sort. Bindable: the caller keeps it (in the address, in the person's preferences) and gives it back." },
    { name: "views", type: "Array<{ id: string; label: string; view: DataTableView }>", description: "Views saved by name, kept by the caller as plain data; choosing one shows it." },
    { name: "onsave", type: "(view: DataTableView) => void", description: "Offers to save the view shown when it is none of the saved ones; the caller names it and keeps it." },
    { name: "pageSize", type: "number", description: "Rows on a page; 25 unless given, 0 for every row on one page." },
    { name: "page", type: "number", description: "The page shown, from 1. Bindable; it goes back to 1 when the view changes." },
    { name: "selectable", type: "boolean", description: "Each row has a box to choose it, and the header a box that chooses every row on the page." },
    { name: "selected", type: "string[]", description: "The keys of the chosen rows. Bindable; they stay chosen across pages and searches." },
    { name: "selectLabel", type: "(row: T) => string", description: "A row's box's name, saying what it chooses (Choose acme). Needed with selectable." },
    { name: "bulk", type: "Snippet<[string[]]>", description: "What can be done with the chosen rows, given their keys: Buttons shown over the list while any are chosen (ui.md U22 Q12)." },
    { name: "onopen", type: "(row: T) => void", description: "Opens a row's detail: the primary column's words become the button that does it. Open a Sheet with it." },
    { name: "empty", type: "Snippet", description: "Shown when there are no rows at all: what the list is, why it is empty and the one action that fills it." },
    { name: "state", type: "'ready' | 'loading'", description: "See the state variants." },
    { name: "density", type: "'comfortable' | 'compact'", description: "How much room each row has, as Table's density." },
    { name: "sticky", type: "'static' | 'sticky'", description: "Whether the header stays while a long page of rows scrolls under it, as Table's header; sticky unless given." },
  ],
  a11y:
    "A native table (Table) whose sortable column headers are buttons and carry aria-sort; the primary column is the row header, its words the button that opens the row. The search is a labelled search field, each chip a toggle button (aria-pressed) that says how many rows it keeps, and a polite status says how many rows are shown after each change. Up and down move the keyboard from a control in one row to the same control in the next or previous row (Tab still goes through every control), and the row the keyboard is in is lit as well as its control's focus ring. A row's box is named by selectLabel; the header's box chooses the page's rows and says mixed when only some are chosen. The page controls are a navigation landmark with Previous and Next buttons and the page in words. Every control is reachable by Tab and at least 48 dp. While loading the region is aria-busy. On a phone the rows are cards that keep their table roles.",
  example:
    '<DataTable caption={t.caption} {columns} rows={customers} rowKey={(c) => c.tenant} words={t.table} {chips} bind:view selectable selectLabel={(c) => t.choose(c.tenant)} onopen={(c) => (open = c)} />',
} as const satisfies ComponentMeta;

export type DataTableState = keyof typeof meta.variants.state.values;
export type SortDirection = "ascending" | "descending";

export interface DataSort {
  key: string;
  direction: SortDirection;
}

/** What a DataTable shows: plain data the caller can keep and give back. */
export interface DataTableView {
  query: string;
  chips: string[];
  sort: DataSort | null;
}

export interface SavedView {
  id: string;
  label: string;
  view: DataTableView;
}

export interface DataColumn<T> {
  key: string;
  label: string;
  /** What the column holds, for its sort and the search, and shown when it has no text or render. */
  value: (row: T) => string | number | null | undefined;
  /** How the value reads when shown and searched (a date, an amount), when it is not the value in words. */
  text?: (row: T) => string;
  /** False when it cannot be sorted; else how two rows compare (ascending), the values' order unless given. */
  sort?: false | ((a: T, b: T) => number);
  /** Draws the cell: badges, a link, the row's actions. */
  render?: Snippet<[T]>;
  align?: "start" | "end";
  /** The column that names the row: its row header, a card's title, and the button that opens the row. */
  primary?: boolean;
  /** How its cell shows when the row is a card: with its label, alone, or not at all. */
  card?: "field" | "bare" | "hidden";
  /** False to leave it out of the search. */
  search?: boolean;
}

export interface DataChip<T> {
  key: string;
  label: string;
  /** Chips of one group widen each other; groups narrow each other. Its own group unless given. */
  group?: string;
  test: (row: T) => boolean;
}

/** Every word a DataTable says, from the screen's content.ts. */
export interface DataTableWords {
  /** The search field's label (Search customers). */
  search: string;
  /** What the search looks in (Name, address or plan). */
  searchHint?: string;
  /** The chips' group, read by screen readers (Show only). */
  chips?: string;
  /** Clears the search and the chips (Clear the search and filters). */
  clear: string;
  /** When nothing matches (No customer matches the search and filters). */
  noMatch: string;
  /** How many rows are shown, of how many (12 of 132 customers). */
  results: (shown: number, total: number) => string;
  /** The rows on the page (21 to 40 of 132). */
  page: (from: number, to: number, total: number) => string;
  /** The page controls' name (Pages). */
  pages: string;
  previous: string;
  next: string;
  /** The header's box (Choose every customer on this page). */
  selectAll?: string;
  /** How many rows are chosen (3 chosen). */
  selected?: (count: number) => string;
  /** Lets go of every chosen row (Clear the choice). */
  clearSelection?: string;
  /** The saved views' label (View). */
  view?: string;
  /** The views list's entry for a view that is none of them (This view). */
  custom?: string;
  /** Saves the view shown (Save this view). */
  save?: string;
  /** Read while loading (Reading customers). */
  loading: string;
}
