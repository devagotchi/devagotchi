import { render, screen, within } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Timeline.svelte?raw";
import Timeline from "./Timeline.svelte";
import { meta, type TimelineTone } from "./Timeline.variants.ts";

interface Run {
  id: string;
  what: string;
  tone?: TimelineTone;
}

const runs: Run[] = [
  { id: "r3", what: "Failed", tone: "danger" },
  { id: "r2", what: "Rolled back", tone: "warning" },
  { id: "r1", what: "Deployed" },
];

const row = createRawSnippet<[Run]>((run) => ({ render: () => `<span>${run().what}</span>` }));
const nothing = createRawSnippet(() => ({ render: () => `<p>Nothing has happened yet.</p>` }));
const key = (run: Run) => run.id;
const tone = (run: Run) => run.tone ?? "success";

describe("Timeline", () => {
  it("is an ordered list named by its label, one entry per event in data order", () => {
    render(Timeline<Run>, { items: runs, item: row, key, label: "Update history" });
    const list = screen.getByRole("list", { name: "Update history" });
    expect(list.tagName).toBe("OL");
    expect(within(list).getAllByRole("listitem").map((li) => li.textContent?.trim())).toEqual(["Failed", "Rolled back", "Deployed"]);
  });

  it("gives each event the tone its function names, neutral when none is given", () => {
    const { unmount } = render(Timeline<Run>, { items: runs, item: row, key, label: "Update history", tone });
    expect(screen.getAllByRole("listitem").map((li) => li.dataset.tone)).toEqual(["danger", "warning", "success"]);
    unmount();
    render(Timeline<Run>, { items: runs, item: row, key, label: "Update history" });
    expect(screen.getAllByRole("listitem").map((li) => li.dataset.tone)).toEqual(Array(3).fill(meta.variants.tone.default));
  });

  it("hides its marks from screen readers, so the event's words carry it", () => {
    render(Timeline<Run>, { items: runs, item: row, key, label: "Update history", tone });
    for (const mark of document.querySelectorAll(".mark")) expect(mark.getAttribute("aria-hidden")).toBe("true");
  });

  it("follows its data, keeping entries by key", async () => {
    const { rerender } = render(Timeline<Run>, { items: runs.slice(1), item: row, key, label: "Update history" });
    const deployed = screen.getByText("Deployed").closest("li");
    await rerender({ items: runs });
    const items = screen.getAllByRole("listitem");
    expect(items.map((li) => li.textContent?.trim())).toEqual(["Failed", "Rolled back", "Deployed"]);
    expect(items[2]).toBe(deployed);
  });

  it("shows its empty state, and no empty list, when there are no events", () => {
    render(Timeline<Run>, { items: [], item: row, key, label: "Update history", empty: nothing });
    expect(screen.getByText("Nothing has happened yet.")).toBeTruthy();
    expect(screen.queryByRole("list")).toBeNull();
  });

  it("styles every variant it declares, and no other", () => {
    expectVariantsStyled(meta, source);
  });
});
