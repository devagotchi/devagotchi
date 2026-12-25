// What a DataTable shows, as plain functions of its rows and its view: the text filter, the chips,
// the sort and the page. The component only draws what these return, so they are tested alone.

import type { DataChip, DataColumn, DataSort, DataTableView, SortDirection } from "./DataTable.variants.ts";

/** A view with no search, no chip and the rows in the order they came. */
export function emptyView(): DataTableView {
  return { query: "", chips: [], sort: null };
}

/** Whether two views show the same rows in the same order (the chips in any order). */
export function sameView(a: DataTableView, b: DataTableView): boolean {
  const chips = (view: DataTableView) => [...view.chips].sort().join("\u0000");
  return (
    a.query.trim() === b.query.trim() &&
    chips(a) === chips(b) &&
    (a.sort?.key ?? "") === (b.sort?.key ?? "") &&
    (a.sort?.direction ?? "") === (b.sort?.direction ?? "")
  );
}

/** How a cell reads: its column's text, else its value in words; nothing for no value. */
export function textOf<T>(column: DataColumn<T>, row: T): string {
  if (column.text) return column.text(row);
  const value = column.value(row);
  return value === null || value === undefined ? "" : String(value);
}

/** Letters without their accents, in lower case, so "Zoë" is found by "zoe". */
function fold(text: string): string {
  return text.normalize("NFKD").replace(/\p{M}/gu, "").toLocaleLowerCase();
}

/** Whether a row holds every word of the query, each in any column that is searched. */
export function matches<T>(row: T, columns: ReadonlyArray<DataColumn<T>>, query: string): boolean {
  const words = fold(query).split(/\s+/).filter(Boolean);
  if (words.length === 0) return true;
  const haystack = columns
    .filter((column) => column.search !== false)
    .map((column) => fold(textOf(column, row)))
    .join("\u0000");
  return words.every((word) => haystack.includes(word));
}

/** Whether a row passes the chips that are on: any chip of a group, and every group. */
export function passesChips<T>(row: T, chips: ReadonlyArray<DataChip<T>>, on: ReadonlyArray<string>): boolean {
  const groups = new Map<string, Array<DataChip<T>>>();
  for (const chip of chips) {
    if (!on.includes(chip.key)) continue;
    const group = chip.group ?? chip.key;
    groups.set(group, [...(groups.get(group) ?? []), chip]);
  }
  return [...groups.values()].every((group) => group.some((chip) => chip.test(row)));
}

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

const isNone = (value: unknown) => value === null || value === undefined || value === "";

/** Two values in order: numbers by size, text as a person reads it (2 before 10), nothing last. */
export function compareValues(a: unknown, b: unknown): number {
  if (isNone(a) || isNone(b)) return isNone(a) === isNone(b) ? 0 : isNone(a) ? 1 : -1;
  if (typeof a === "number" && typeof b === "number") return a - b;
  return collator.compare(String(a), String(b));
}

/** The rows in the sort's order; rows that compare the same keep the order they came in. A row with
 *  nothing in the column stays last whichever way it is sorted, unless the column sorts itself. */
export function sortRows<T>(rows: ReadonlyArray<T>, columns: ReadonlyArray<DataColumn<T>>, sort: DataSort | null): T[] {
  const column = sort ? columns.find((each) => each.key === sort.key && each.sort !== false) : undefined;
  if (!sort || !column) return [...rows];
  const own = typeof column.sort === "function" ? column.sort : undefined;
  const by = own ?? ((a: T, b: T) => compareValues(column.value(a), column.value(b)));
  const sign = sort.direction === "ascending" ? 1 : -1;
  return rows
    .map((row, index) => ({ row, index, blank: !own && isNone(column.value(row)) }))
    .sort((a, b) => {
      if (a.blank || b.blank) return a.blank === b.blank ? a.index - b.index : a.blank ? 1 : -1;
      return sign * by(a.row, b.row) || a.index - b.index;
    })
    .map(({ row }) => row);
}

/** The rows the view shows: those that match its search and its chips, in its order. */
export function shownRows<T>(
  rows: ReadonlyArray<T>,
  columns: ReadonlyArray<DataColumn<T>>,
  chips: ReadonlyArray<DataChip<T>>,
  view: DataTableView,
): T[] {
  const kept = rows.filter((row) => matches(row, columns, view.query) && passesChips(row, chips, view.chips));
  return sortRows(kept, columns, view.sort);
}

/** How many rows each chip would keep, with the search and the other groups' chips as they are. */
export function chipCounts<T>(
  rows: ReadonlyArray<T>,
  columns: ReadonlyArray<DataColumn<T>>,
  chips: ReadonlyArray<DataChip<T>>,
  view: DataTableView,
): Record<string, number> {
  const counts: Record<string, number> = {};
  for (const chip of chips) {
    const group = chip.group ?? chip.key;
    // The chips of its own group are or-ed with it, so they are left out of its count.
    const others = view.chips.filter((key) => {
      const other = chips.find((each) => each.key === key);
      return other && (other.group ?? other.key) !== group;
    });
    counts[chip.key] = rows.filter(
      (row) => matches(row, columns, view.query) && passesChips(row, chips, others) && chip.test(row),
    ).length;
  }
  return counts;
}

/** The sort after its column's header is pressed: ascending, then descending, then the rows' own order. */
export function nextSort(current: DataSort | null, key: string): DataSort | null {
  if (current?.key !== key) return { key, direction: "ascending" };
  const order: Array<SortDirection | null> = ["ascending", "descending", null];
  const next = order[order.indexOf(current.direction) + 1] ?? null;
  return next ? { key, direction: next } : null;
}

export interface Page<T> {
  rows: T[];
  /** The page shown, from 1, never past the last. */
  page: number;
  pages: number;
  /** The first and last row shown, counted from 1; 0 and 0 when there are none. */
  from: number;
  to: number;
  total: number;
}

/** One page of the rows; a size of 0 is every row on one page. */
export function pageOf<T>(rows: ReadonlyArray<T>, page: number, size: number): Page<T> {
  const total = rows.length;
  const per = size > 0 ? size : Math.max(total, 1);
  const pages = Math.max(1, Math.ceil(total / per));
  const at = Math.min(Math.max(1, Math.floor(page) || 1), pages);
  const start = (at - 1) * per;
  const shown = rows.slice(start, start + per);
  return { rows: shown, page: at, pages, from: shown.length ? start + 1 : 0, to: start + shown.length, total };
}

/** The row the up and down keys move to from row `at` of `count`: the next or previous, never past
 *  the ends; undefined for any other key, or at an end. */
export function rowStep(key: string, at: number, count: number): number | undefined {
  if (at < 0) return undefined;
  if (key === "ArrowDown" && at + 1 < count) return at + 1;
  if (key === "ArrowUp" && at > 0) return at - 1;
  return undefined;
}
