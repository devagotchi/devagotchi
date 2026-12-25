import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { observeErrorsGet } from "../../../../../api/generated/observe.ts";
import ErrorsView from "./ErrorsView.svelte";
import { content } from "./content.ts";
import { day, notYet, quiet, searched } from "./fixtures.ts";

describe("ErrorsView", () => {
  it("draws the counts, the codes over time and each error, a customer's request withheld", () => {
    render(ErrorsView, { view: { kind: "shown", answer: day }, hours: 24 });
    expect(screen.getAllByText(content.figures.total).length).toBeGreaterThan(0);
    expect(screen.getAllByText(content.chart.title).length).toBeGreaterThan(0);
    const table = screen.getByRole("table", { name: content.rows.caption });
    const link = within(table).getByRole("link", { name: content.rows.open("r-4bf92f3577b34da6") });
    expect(link.getAttribute("href")).toBe(`${content.paths.request}?id=r-4bf92f3577b34da6`);
    expect(within(table).getByText(content.rows.withheld)).toBeTruthy();
    expect(screen.getByText(content.rows.withheldNote(1))).toBeTruthy();
  });

  it("finds one request's errors, and shows every error again", async () => {
    const onsearch = vi.fn();
    const { unmount } = render(ErrorsView, { view: { kind: "shown", answer: day }, hours: 24, onsearch });
    await userEvent.type(screen.getByRole("searchbox", { name: content.search.label }), "r-4bf92f3577b34da6");
    await userEvent.click(screen.getByRole("button", { name: content.search.find }));
    expect(onsearch).toHaveBeenCalledWith("r-4bf92f3577b34da6");
    unmount();
    render(ErrorsView, { view: { kind: "shown", answer: searched }, hours: 24, request: "r-4bf92f3577b34da6", onsearch });
    expect(screen.getByText(content.search.found("r-4bf92f3577b34da6", 1))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.search.clear }));
    expect(onsearch).toHaveBeenLastCalledWith(undefined);
  });

  it("says when nothing was refused, and names a refusal in words", () => {
    const { unmount } = render(ErrorsView, { view: { kind: "shown", answer: quiet }, hours: 1 });
    expect(screen.getByText(content.rows.none)).toBeTruthy();
    unmount();
    render(ErrorsView, { view: { kind: "refused", error: notYet }, hours: 24 });
    expect(screen.getByText(content.refusals.not_available ?? "")).toBeTruthy();
  });

  it("has words for every refusal its endpoint declares", () => {
    for (const code of observeErrorsGet.refusals) expect(content.refusals[code], code).toBeTruthy();
  });
});
