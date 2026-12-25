import { describe, expect, it } from "vitest";
import type { DataChip, DataColumn } from "./DataTable.variants.ts";
import { chipCounts, compareValues, emptyView, matches, nextSort, pageOf, passesChips, rowStep, sameView, shownRows, sortRows } from "./rows.ts";

interface Row {
  id: string;
  name: string;
  plan: string;
  calls: number | null;
  waiting: boolean;
}

const rows: Row[] = [
  { id: "1", name: "acme", plan: "Pro", calls: 40, waiting: false },
  { id: "2", name: "Zoë labs", plan: "Free", calls: 2, waiting: true },
  { id: "3", name: "globex", plan: "Team", calls: null, waiting: false },
  { id: "4", name: "item 10", plan: "Pro", calls: 900, waiting: true },
  { id: "5", name: "item 2", plan: "Free", calls: 40, waiting: false },
];

const columns: Array<DataColumn<Row>> = [
  { key: "name", label: "Customer", value: (r) => r.name },
  { key: "plan", label: "Plan", value: (r) => r.plan },
  { key: "calls", label: "Calls", value: (r) => r.calls, text: (r) => (r.calls === null ? "none" : `${r.calls} calls`) },
  { key: "secret", label: "Secret", value: (r) => `hidden-${r.id}`, search: false },
];

const chips: Array<DataChip<Row>> = [
  { key: "waiting", label: "Waiting", test: (r) => r.waiting },
  { key: "free", label: "Free", group: "plan", test: (r) => r.plan === "Free" },
  { key: "pro", label: "Pro", group: "plan", test: (r) => r.plan === "Pro" },
];

const ids = (list: Row[]) => list.map((r) => r.id);

describe("DataTable rows", () => {
  it("finds every word of the search, in any searched column's text, without case or accents", () => {
    expect(matches(rows[1] as Row, columns, "zoe")).toBe(true);
    expect(matches(rows[1] as Row, columns, "LABS free")).toBe(true);
    expect(matches(rows[1] as Row, columns, "labs pro")).toBe(false);
    expect(matches(rows[0] as Row, columns, "40 calls")).toBe(true);
    expect(matches(rows[0] as Row, columns, "hidden-1")).toBe(false);
    expect(matches(rows[0] as Row, columns, "   ")).toBe(true);
  });

  it("widens with chips of one group and narrows across groups", () => {
    expect(ids(rows.filter((r) => passesChips(r, chips, ["free", "pro"])))).toEqual(["1", "2", "4", "5"]);
    expect(ids(rows.filter((r) => passesChips(r, chips, ["free", "pro", "waiting"])))).toEqual(["2", "4"]);
    expect(ids(rows.filter((r) => passesChips(r, chips, [])))).toEqual(ids(rows));
  });

  it("sorts numbers by size, words as read (2 before 10), keeps ties in order and nothing last", () => {
    expect(compareValues(2, 10)).toBeLessThan(0);
    expect(compareValues("item 2", "item 10")).toBeLessThan(0);
    expect(compareValues(null, 1)).toBeGreaterThan(0);
    expect(ids(sortRows(rows, columns, { key: "calls", direction: "ascending" }))).toEqual(["2", "1", "5", "4", "3"]);
    expect(ids(sortRows(rows, columns, { key: "calls", direction: "descending" }))).toEqual(["4", "1", "5", "2", "3"]);
    expect(ids(sortRows(rows, columns, { key: "name", direction: "ascending" }))).toEqual(["1", "3", "5", "4", "2"]);
    expect(ids(sortRows(rows, columns, null))).toEqual(ids(rows));
  });

  it("sorts by a column's own comparison, and never by a column that cannot be sorted", () => {
    const own: Array<DataColumn<Row>> = [
      { key: "plan", label: "Plan", value: (r) => r.plan, sort: (a, b) => ["Free", "Pro", "Team"].indexOf(a.plan) - ["Free", "Pro", "Team"].indexOf(b.plan) },
      { key: "name", label: "Customer", value: (r) => r.name, sort: false },
    ];
    expect(ids(sortRows(rows, own, { key: "plan", direction: "descending" }))).toEqual(["3", "1", "4", "2", "5"]);
    expect(ids(sortRows(rows, own, { key: "name", direction: "ascending" }))).toEqual(ids(rows));
  });

  it("shows what the view's search and chips keep, in its order", () => {
    expect(ids(shownRows(rows, columns, chips, { query: "item", chips: ["pro", "free"], sort: { key: "calls", direction: "descending" } }))).toEqual(["4", "5"]);
  });

  it("counts what each chip would keep, leaving its own group's chips out", () => {
    expect(chipCounts(rows, columns, chips, { query: "", chips: ["pro"], sort: null })).toEqual({ waiting: 1, free: 2, pro: 2 });
    expect(chipCounts(rows, columns, chips, { query: "", chips: ["waiting"], sort: null })).toEqual({ waiting: 2, free: 1, pro: 1 });
  });

  it("sorts a column ascending, then descending, then not at all", () => {
    expect(nextSort(null, "calls")).toEqual({ key: "calls", direction: "ascending" });
    expect(nextSort({ key: "calls", direction: "ascending" }, "calls")).toEqual({ key: "calls", direction: "descending" });
    expect(nextSort({ key: "calls", direction: "descending" }, "calls")).toBeNull();
    expect(nextSort({ key: "calls", direction: "descending" }, "name")).toEqual({ key: "name", direction: "ascending" });
  });

  it("pages the rows and never runs past the last page", () => {
    expect(pageOf(rows, 1, 2)).toMatchObject({ page: 1, pages: 3, from: 1, to: 2, total: 5 });
    expect(ids(pageOf(rows, 3, 2).rows)).toEqual(["5"]);
    expect(pageOf(rows, 9, 2)).toMatchObject({ page: 3, from: 5, to: 5 });
    expect(pageOf(rows, 1, 0)).toMatchObject({ pages: 1, from: 1, to: 5 });
    expect(pageOf([], 1, 25)).toMatchObject({ page: 1, pages: 1, from: 0, to: 0, total: 0 });
  });

  it("tells views apart by what they show, not by how their chips are listed", () => {
    expect(sameView({ query: " acme ", chips: ["a", "b"], sort: null }, { query: "acme", chips: ["b", "a"], sort: null })).toBe(true);
    expect(sameView(emptyView(), { query: "", chips: [], sort: { key: "calls", direction: "ascending" } })).toBe(false);
  });

  it("moves up and down a row at a time, never past the ends", () => {
    expect(rowStep("ArrowDown", 0, 3)).toBe(1);
    expect(rowStep("ArrowDown", 2, 3)).toBeUndefined();
    expect(rowStep("ArrowUp", 1, 3)).toBe(0);
    expect(rowStep("ArrowUp", 0, 3)).toBeUndefined();
    expect(rowStep("ArrowLeft", 1, 3)).toBeUndefined();
    expect(rowStep("ArrowDown", -1, 3)).toBeUndefined();
  });
});
