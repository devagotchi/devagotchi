import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { createRawSnippet } from "svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Table.svelte?raw";
import Table from "./Table.svelte";
import { meta, type Column } from "./Table.variants.ts";

interface Machine {
  id: string;
  name: string;
  sessions: number;
}

const columns: Column[] = [
  { key: "name", label: "Machine" },
  { key: "sessions", label: "Sessions", align: "end" },
];

const rows: Machine[] = [
  { id: "m1", name: "office-pc", sessions: 3 },
  { id: "m2", name: "pixel-9", sessions: 1 },
];

const cell = createRawSnippet((row: () => Machine, key: () => string) => ({
  render: () => `<span>${String(row()[key() as keyof Machine])}</span>`,
}));

const empty = createRawSnippet(() => ({ render: () => "<span>No machines yet.</span>" }));

/** The table, its records typed as machines (render() cannot infer a generic component's T). */
const MachineTable = Table<Machine>;

const base = { caption: "Machines", columns, rows, rowKey: (row: Machine) => row.id, cell };

describe("Table", () => {
  it("is a table named by its caption, with column headers and one row per record", () => {
    render(MachineTable, base);
    const table = screen.getByRole("table", { name: "Machines" });
    const headers = within(table).getAllByRole("columnheader");
    expect(headers.map((th) => th.textContent)).toEqual(["Machine", "Sessions"]);
    expect(headers.every((th) => th.getAttribute("scope") === "col")).toBe(true);
    const bodyRows = within(table).getAllByRole("row").slice(1);
    expect(bodyRows.map((tr) => within(tr).getAllByRole("cell").map((td) => td.textContent))).toEqual([
      ["office-pc", "3"],
      ["pixel-9", "1"],
    ]);
  });

  it("names every column for screen readers, hiding from sight a name the cells make plain", () => {
    const withActions: Column[] = [...columns, { key: "actions", label: "Actions", labelHidden: true }];
    render(MachineTable, { ...base, columns: withActions });
    const headers = screen.getAllByRole("columnheader");
    const actions = headers.at(-1);
    expect(actions?.textContent).toBe("Actions");
    expect(actions?.querySelector(".hidden")?.textContent).toBe("Actions");
    expect(headers.every((header) => (header.textContent ?? "").trim() !== "")).toBe(true);
  });

  it("sits in a focusable region named by the caption, so a keyboard can scroll it", async () => {
    render(MachineTable, base);
    const region = screen.getByRole("region", { name: "Machines" });
    expect(region.dataset.density).toBe(meta.variants.density.default);
    await userEvent.tab();
    expect(document.activeElement).toBe(region);
  });

  it("aligns a column to the end when asked", () => {
    render(MachineTable, base);
    expect(screen.getByRole("columnheader", { name: "Sessions" }).dataset.align).toBe("end");
    expect(screen.getByRole("cell", { name: "3" }).dataset.align).toBe("end");
    expect(screen.getByRole("columnheader", { name: "Machine" }).dataset.align).toBe("start");
  });

  it("can hide its caption from sight but keeps it as the name", () => {
    render(MachineTable, { ...base, captionHidden: true });
    const table = screen.getByRole("table", { name: "Machines" });
    expect(table.querySelector("caption")?.classList.contains("hidden")).toBe(true);
  });

  it("shows the empty state in one full-width row when there are no records", () => {
    render(MachineTable, { ...base, rows: [], empty });
    const only = screen.getByRole("cell", { name: "No machines yet." });
    expect(only.getAttribute("colspan")).toBe(String(columns.length));
  });

  it("shows no body rows and no empty row when there are no records and no empty state", () => {
    render(MachineTable, { ...base, rows: [] });
    expect(screen.getAllByRole("row")).toHaveLength(1);
  });

  it("takes the compact density", () => {
    render(MachineTable, { ...base, density: "compact" });
    expect(screen.getByRole("region").dataset.density).toBe("compact");
  });

  it("makes a row header of a column, says how a column is sorted and draws its header's content", () => {
    const header = createRawSnippet((column: () => Column) => ({ render: () => `<button>${column().label}</button>` }));
    const sorted: Column[] = [
      { key: "name", label: "Machine", rowHeader: true, sort: "ascending" },
      { key: "sessions", label: "Sessions", align: "end", sort: "none" },
    ];
    render(MachineTable, { ...base, columns: sorted, header });
    const table = screen.getByRole("table", { name: "Machines" });
    expect(within(table).getByRole("columnheader", { name: "Machine" }).getAttribute("aria-sort")).toBe("ascending");
    expect(within(table).getByRole("columnheader", { name: "Sessions" }).getAttribute("aria-sort")).toBe("none");
    expect(within(table).getAllByRole("button").map((b) => b.textContent)).toEqual(["Machine", "Sessions"]);
    const rowHeader = within(table).getByRole("rowheader", { name: "office-pc" });
    expect(rowHeader.getAttribute("scope")).toBe("row");
  });

  it("draws chosen rows as chosen", () => {
    render(MachineTable, { ...base, selected: (row: Machine) => row.id === "m2" });
    const rows = screen.getAllByRole("row").slice(1);
    expect(rows.map((tr) => tr.dataset.selected ?? "")).toEqual(["", "true"]);
  });

  it("keeps its header over a long list, and as cards keeps its table roles and gives each cell its label", () => {
    render(MachineTable, { ...base, sticky: "sticky", narrow: "cards" });
    expect(screen.getByRole("region").dataset.header).toBe("sticky");
    const table = screen.getByRole("table", { name: "Machines" });
    expect(table.getAttribute("role")).toBe("table");
    expect(table.closest(".frame")?.getAttribute("data-narrow")).toBe("cards");
    const first = within(table).getAllByRole("row")[1] as HTMLElement;
    const labels = [...first.querySelectorAll(".cell-label")].map((label) => label.textContent);
    expect(labels).toEqual(["Machine", "Sessions"]);
    expect(first.querySelector(".cell-label")?.getAttribute("aria-hidden")).toBe("true");
  });

  it("styles every variant it declares, and no other", () => {
    expectVariantsStyled(meta, source);
  });
});
