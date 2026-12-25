import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { createRawSnippet } from "svelte";
import { describe, expect, it, vi } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./DataTable.svelte?raw";
import DataTable from "./DataTable.svelte";
import { meta, type DataChip, type DataColumn, type DataTableWords, type SavedView } from "./DataTable.variants.ts";

interface Row {
  id: string;
  name: string;
  plan: string;
  calls: number;
  waiting: boolean;
}

const rows: Row[] = Array.from({ length: 30 }, (_, i) => ({
  id: `t${i + 1}`,
  name: `tenant ${String(i + 1).padStart(2, "0")}`,
  plan: i % 3 === 0 ? "Pro" : "Free",
  calls: (i * 37) % 100,
  waiting: i % 10 === 0,
}));

const columns: Array<DataColumn<Row>> = [
  { key: "name", label: "Customer", value: (r) => r.name, primary: true },
  { key: "plan", label: "Plan", value: (r) => r.plan },
  { key: "calls", label: "Calls", value: (r) => r.calls, align: "end", search: false },
  { key: "note", label: "Note", value: () => "", sort: false },
];

const chips: Array<DataChip<Row>> = [
  { key: "waiting", label: "Waiting", test: (r) => r.waiting },
  { key: "pro", label: "Pro", group: "plan", test: (r) => r.plan === "Pro" },
];

const words: DataTableWords = {
  search: "Search customers",
  chips: "Show only",
  clear: "Clear the search and filters",
  noMatch: "No customer matches.",
  results: (shown, total) => `${shown} of ${total} customers`,
  page: (from, to, total) => `${from} to ${to} of ${total}`,
  pages: "Pages",
  previous: "Previous",
  next: "Next",
  selectAll: "Choose every customer on this page",
  selected: (count) => `${count} chosen`,
  clearSelection: "Clear the choice",
  view: "View",
  custom: "This view",
  save: "Save this view",
  loading: "Reading customers",
};

/** The table, its records typed as rows (render() cannot infer a generic component's T). */
const RowTable = DataTable<Row>;
const base = { caption: "Customers", columns, rows, rowKey: (r: Row) => r.id, words, chips, pageSize: 10 };

const bodyNames = () =>
  within(screen.getByRole("table", { name: "Customers" }))
    .getAllByRole("rowheader")
    .map((th) => th.textContent?.trim());

describe("DataTable", () => {
  it("is a table named by its caption, its sortable headers buttons that say how it is sorted", async () => {
    render(RowTable, base);
    const table = screen.getByRole("table", { name: "Customers" });
    const calls = within(table).getByRole("columnheader", { name: "Calls" });
    expect(calls.getAttribute("aria-sort")).toBe("none");
    expect(within(table).getByRole("columnheader", { name: "Note" }).hasAttribute("aria-sort")).toBe(false);
    expect(within(table).queryByRole("button", { name: "Note" })).toBeNull();
    const user = userEvent.setup();
    await user.click(within(calls).getByRole("button", { name: "Calls" }));
    expect(calls.getAttribute("aria-sort")).toBe("ascending");
    await user.click(within(calls).getByRole("button", { name: "Calls" }));
    expect(calls.getAttribute("aria-sort")).toBe("descending");
    expect(bodyNames()[0]).toBe("tenant 28");
    await user.click(within(calls).getByRole("button", { name: "Calls" }));
    expect(calls.getAttribute("aria-sort")).toBe("none");
    expect(bodyNames()[0]).toBe("tenant 01");
  });

  it("searches as the person types, says how many it shows and starts again from the first page", async () => {
    render(RowTable, base);
    const user = userEvent.setup();
    await user.click(screen.getByRole("button", { name: "Next" }));
    expect(screen.getByText("11 to 20 of 30")).toBeTruthy();
    // Every word is found somewhere: "tenant" and a 0 in 01 to 09, 10, 20 and 30.
    await user.type(screen.getByRole("searchbox", { name: "Search customers" }), "tenant 0");
    expect(screen.getByRole("status").textContent).toBe("12 of 30 customers");
    expect(screen.getByText("1 to 10 of 12")).toBeTruthy();
    expect(bodyNames()).toHaveLength(10);
    await user.clear(screen.getByRole("searchbox", { name: "Search customers" }));
    await user.type(screen.getByRole("searchbox", { name: "Search customers" }), "tenant 05");
    expect(bodyNames()).toEqual(["tenant 05"]);
    expect(screen.queryByRole("navigation", { name: "Pages" })).toBeNull();
  });

  it("narrows with chips that say how many each keeps, and clears them", async () => {
    render(RowTable, base);
    const group = screen.getByRole("group", { name: "Show only" });
    const waiting = within(group).getByRole("button", { name: "Waiting 3" });
    expect(waiting.getAttribute("aria-pressed")).toBe("false");
    const user = userEvent.setup();
    await user.click(waiting);
    expect(waiting.getAttribute("aria-pressed")).toBe("true");
    expect(bodyNames()).toEqual(["tenant 01", "tenant 11", "tenant 21"]);
    expect(within(group).getByRole("button", { name: "Pro 1" })).toBeTruthy();
    await user.click(within(group).getByRole("button", { name: "Clear the search and filters" }));
    expect(screen.getByRole("status").textContent).toBe("30 of 30 customers");
  });

  it("pages through the rows in a navigation named by its words", async () => {
    render(RowTable, base);
    const pages = screen.getByRole("navigation", { name: "Pages" });
    const previous = within(pages).getByRole("button", { name: "Previous" }) as HTMLButtonElement;
    expect(previous.disabled).toBe(true);
    expect(within(pages).getByText("1 to 10 of 30")).toBeTruthy();
    const user = userEvent.setup();
    await user.click(within(pages).getByRole("button", { name: "Next" }));
    await user.click(within(pages).getByRole("button", { name: "Next" }));
    expect(within(pages).getByText("21 to 30 of 30")).toBeTruthy();
    expect((within(pages).getByRole("button", { name: "Next" }) as HTMLButtonElement).disabled).toBe(true);
    expect(bodyNames()[0]).toBe("tenant 21");
  });

  it("chooses rows by their boxes and the page by the header's, says how many, and hands them to its actions", async () => {
    const bulk = createRawSnippet((keys: () => string[]) => ({ render: () => `<button>Let ${keys().length} in</button>` }));
    render(RowTable, { ...base, selectable: true, selectLabel: (r: Row) => `Choose ${r.name}`, bulk });
    const user = userEvent.setup();
    await user.click(screen.getByRole("checkbox", { name: "Choose tenant 02" }));
    expect(screen.getByText("1 chosen")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Let 1 in" })).toBeTruthy();
    const all = screen.getByRole("checkbox", { name: "Choose every customer on this page" }) as HTMLInputElement;
    expect(all.indeterminate).toBe(true);
    await user.click(all);
    expect(screen.getByText("10 chosen")).toBeTruthy();
    expect(all.checked).toBe(true);
    expect(screen.getAllByRole("row").filter((tr) => tr.dataset.selected === "true")).toHaveLength(10);
    await user.click(screen.getByRole("button", { name: "Clear the choice" }));
    expect(screen.queryByText(/chosen/)).toBeNull();
  });

  it("opens a row's detail from the words that name it, its row header", async () => {
    const onopen = vi.fn();
    render(RowTable, { ...base, onopen });
    const header = screen.getAllByRole("rowheader")[1] as HTMLElement;
    await userEvent.setup().click(within(header).getByRole("button", { name: "tenant 02" }));
    expect(onopen).toHaveBeenCalledWith(rows[1]);
  });

  it("moves the keyboard up and down the rows, to the same control in the next or previous row", async () => {
    render(RowTable, { ...base, onopen: vi.fn(), selectable: true, selectLabel: (r: Row) => `Choose ${r.name}` });
    const user = userEvent.setup();
    screen.getByRole("button", { name: "tenant 01" }).focus();
    await user.keyboard("{ArrowDown}");
    expect(document.activeElement).toBe(screen.getByRole("button", { name: "tenant 02" }));
    await user.keyboard("{ArrowDown}{ArrowUp}{ArrowUp}");
    expect(document.activeElement).toBe(screen.getByRole("button", { name: "tenant 01" }));
    screen.getByRole("checkbox", { name: "Choose tenant 03" }).focus();
    await user.keyboard("{ArrowUp}");
    expect(document.activeElement).toBe(screen.getByRole("checkbox", { name: "Choose tenant 02" }));
    expect((document.activeElement as HTMLInputElement).checked).toBe(false);
    screen.getByRole("button", { name: "tenant 10" }).focus();
    await user.keyboard("{ArrowDown}");
    expect(document.activeElement).toBe(screen.getByRole("button", { name: "tenant 10" }));
  });

  it("shows a saved view when it is chosen, and offers to save one that is none of them", async () => {
    const views: SavedView[] = [
      { id: "all", label: "Every customer", view: { query: "", chips: [], sort: null } },
      { id: "busy", label: "Busiest first", view: { query: "", chips: [], sort: { key: "calls", direction: "descending" } } },
    ];
    const onsave = vi.fn();
    render(RowTable, { ...base, views, onsave });
    const select = screen.getByRole("combobox", { name: "View" }) as HTMLSelectElement;
    expect(select.value).toBe("all");
    expect(screen.queryByRole("button", { name: "Save this view" })).toBeNull();
    const user = userEvent.setup();
    await user.selectOptions(select, "busy");
    expect(screen.getByRole("columnheader", { name: "Calls" }).getAttribute("aria-sort")).toBe("descending");
    await user.click(screen.getByRole("button", { name: "Pro 10" }));
    expect(select.value).toBe("");
    await user.click(screen.getByRole("button", { name: "Save this view" }));
    expect(onsave).toHaveBeenCalledWith({ query: "", chips: ["pro"], sort: { key: "calls", direction: "descending" } });
  });

  it("while loading is busy, says so, and shows no rows", () => {
    render(RowTable, { ...base, state: "loading" });
    expect(screen.getByRole("region", { name: "Customers" }).getAttribute("aria-busy")).toBe("true");
    expect(screen.getByRole("status").textContent).toBe("Reading customers");
    expect(screen.queryAllByRole("rowheader")).toHaveLength(0);
    expect((screen.getByRole("searchbox") as HTMLInputElement).disabled).toBe(true);
  });

  it("teaches when there are no rows, and offers to clear when none match", async () => {
    const empty = createRawSnippet(() => ({ render: () => "<span>No customers yet.</span>" }));
    const { unmount } = render(RowTable, { ...base, rows: [], empty });
    expect(screen.getByText("No customers yet.")).toBeTruthy();
    unmount();
    render(RowTable, { ...base, view: { query: "nobody", chips: [], sort: null } });
    expect(screen.getByText("No customer matches.")).toBeTruthy();
    const table = screen.getByRole("table", { name: "Customers" });
    await userEvent.setup().click(within(table).getByRole("button", { name: "Clear the search and filters" }));
    expect(bodyNames()).toHaveLength(10);
  });

  it("styles every variant it declares, and no other", () => expectVariantsStyled(meta, source));
});
