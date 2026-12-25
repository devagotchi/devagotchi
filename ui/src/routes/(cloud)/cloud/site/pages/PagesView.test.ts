import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { sitePageRestore, sitePageSave, sitePagesList } from "../../../../../api/generated/site.ts";
import PagesView from "./PagesView.svelte";
import { content as t } from "./content.ts";
import { fixtures } from "./fixtures.ts";
import { changesOf, draftOf, over, rowOf, sentOf, shownWith } from "./state.ts";

// jsdom has no showModal(): open and close only set the attribute, as the browser does.
const original = { showModal: HTMLDialogElement.prototype.showModal, close: HTMLDialogElement.prototype.close };
beforeAll(() => {
  HTMLDialogElement.prototype.showModal = function (this: HTMLDialogElement) {
    this.setAttribute("open", "");
  };
  HTMLDialogElement.prototype.close = function (this: HTMLDialogElement) {
    this.removeAttribute("open");
  };
});
afterAll(() => {
  HTMLDialogElement.prototype.showModal = original.showModal;
  HTMLDialogElement.prototype.close = original.close;
});

/** A row the fixtures have. */
function must<T>(value: T | undefined): T {
  if (value === undefined) throw new Error("the fixtures have no such row");
  return value;
}
const about = must(rowOf(fixtures.own, "about"));
const landing = must(rowOf(fixtures.changed, "landing"));

describe("Site › Pages", () => {
  it("lists every page with its search title and whether it can be found, and opens one", async () => {
    const onopen = vi.fn();
    render(PagesView, { view: { kind: "shown", answer: fixtures.changed }, onopen });
    expect(screen.getByText(t.count(11, 12))).toBeTruthy();
    const table = screen.getByRole("table", { name: t.table.caption });
    expect(within(table).getAllByRole("row")).toHaveLength(13);
    expect(within(table).getByText("Your AI, your servers: one address for every AI app")).toBeTruthy();
    expect(within(table).getAllByText(t.table.hidden)).toHaveLength(1);
    await userEvent.click(within(table).getByRole("button", { name: t.pages.about }));
    expect(onopen).toHaveBeenCalledWith("about");
  });

  it("counts a field against its limit and shows the search result and card as they will be, while typed", async () => {
    render(PagesView, { view: { kind: "shown", answer: fixtures.own, open: "about" } });
    const field = screen.getByRole("textbox", { name: t.editor.fields.title.label });
    expect(screen.getByText(t.editor.count(0, 60))).toBeTruthy();
    const search = screen.getByRole("figure", { name: t.editor.search });
    expect(within(search).getByText(about.own.title)).toBeTruthy();
    await userEvent.type(field, "Who runs it");
    expect(screen.getByText(t.editor.count(11, 60))).toBeTruthy();
    expect(within(search).getByText("Who runs it")).toBeTruthy();
    expect(within(screen.getByRole("figure", { name: t.editor.card })).getByText("Who runs it")).toBeTruthy();
    expect(within(search).getByText("acme.example › about")).toBeTruthy();
  });

  it("reviews the changes before saving them, and sends exactly them", async () => {
    const onsave = vi.fn();
    render(PagesView, { view: { kind: "shown", answer: fixtures.own, open: "about" }, onsave });
    const review = screen.getByRole("button", { name: t.editor.review });
    expect(review.hasAttribute("disabled")).toBe(true);
    await userEvent.type(screen.getByRole("textbox", { name: t.editor.fields.description.label }), "The people behind it.");
    await userEvent.click(screen.getByRole("checkbox", { name: t.editor.fields.indexed.label }));
    await userEvent.click(review);
    const dialog = screen.getByRole("dialog", { name: t.confirm.title });
    const lines = within(within(dialog).getByRole("list", { name: t.confirm.label })).getAllByRole("listitem");
    expect(lines.map((line) => line.textContent)).toEqual([
      t.confirm.line(t.editor.fields.description.label, t.confirm.empty, "The people behind it."),
      t.confirm.line(t.editor.fields.indexed.label, t.confirm.yes, t.confirm.no),
    ]);
    expect(onsave).not.toHaveBeenCalled();
    await userEvent.click(within(dialog).getByRole("button", { name: t.confirm.confirm }));
    expect(onsave).toHaveBeenCalledWith("about", { title: "", description: "The people behind it.", image: "", indexed: false });
  });

  it("refuses to review what is over its limit, and offers the site's words back only on a changed page", async () => {
    const onrestore = vi.fn();
    const { unmount } = render(PagesView, { view: { kind: "shown", answer: fixtures.own, open: "about" }, start: { ...draftOf(about), title: "x".repeat(61) } });
    expect(screen.getByRole("button", { name: t.editor.review }).hasAttribute("disabled")).toBe(true);
    expect(screen.getByText(t.editor.tooLong)).toBeTruthy();
    expect(screen.queryByRole("button", { name: t.editor.restore })).toBeNull();
    unmount();
    render(PagesView, { view: { kind: "shown", answer: fixtures.changed, open: "landing" }, onrestore });
    await userEvent.click(screen.getByRole("button", { name: t.editor.restore }));
    expect(onrestore).toHaveBeenCalledWith("landing");
    expect(screen.getByText(t.editor.changedBy("Grace Hopper", t.time(1766656800)))).toBeTruthy();
  });

  it("lets someone without content:manage read and change nothing", () => {
    render(PagesView, { view: { kind: "shown", answer: fixtures.readOnly, open: "landing" } });
    expect(screen.getByText(t.viewOnly.title)).toBeTruthy();
    expect((screen.getByRole("textbox", { name: t.editor.fields.title.label }) as HTMLInputElement).disabled).toBe(true);
    expect(screen.queryByRole("button", { name: t.editor.review })).toBeNull();
  });

  it("says a refusal in its words", () => {
    render(PagesView, { view: { kind: "shown", answer: fixtures.own, open: "about", error: { change: "save", error: fixtures.tooLong } } });
    expect(screen.getAllByText(fixtures.tooLong.message).length).toBeGreaterThan(0);
    expect(screen.getByText(t.refusals["title_too_long"]?.title ?? "")).toBeTruthy();
  });

  it("has words for every refusal its endpoints declare", () => {
    for (const endpoint of [sitePagesList, sitePageSave, sitePageRestore]) {
      for (const code of endpoint.refusals) expect(t.refusals[code], `${endpoint.name}: ${code}`).toBeDefined();
    }
  });
});

describe("Site › Pages' rules", () => {
  it("sends empty words as the site's own, and keeps words as one line", () => {
    expect(sentOf("about", { title: "  Who  runs\nit ", description: " ", image: "", indexed: true })).toEqual({
      page: "about",
      title: "Who runs it",
      description: null,
      image: null,
      indexed: true,
    });
  });

  it("shows the site's own words where the draft has none, and the draft's where it has", () => {
    expect(shownWith(landing, draftOf(landing))).toEqual(landing.served);
    expect(shownWith(landing, { title: "", description: "", image: "", indexed: true })).toEqual(landing.own);
  });

  it("finds only what changed, and what is over its limit", () => {
    expect(changesOf(landing, draftOf(landing))).toEqual([]);
    expect(changesOf(landing, { ...draftOf(landing), image: "" })).toEqual([
      t.confirm.line(t.editor.fields.image.label, "icon-512.png", t.confirm.empty),
    ]);
    expect(over(fixtures.own, { ...draftOf(about), description: "é".repeat(160) })).toBe(false);
    expect(over(fixtures.own, { ...draftOf(about), description: "é".repeat(161) })).toBe(true);
  });
});
