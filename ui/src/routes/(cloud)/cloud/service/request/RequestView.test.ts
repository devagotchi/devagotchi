import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { observeRequestGet } from "../../../../../api/generated/observe.ts";
import RequestView from "./RequestView.svelte";
import { content } from "./content.ts";
import { failed, notKept, sampled } from "./fixtures.ts";

describe("RequestView", () => {
  it("draws the request, why it was kept, every step on one time line and its lines in order", () => {
    render(RequestView, { view: { kind: "shown", answer: failed } });
    expect(screen.getByText(content.keptBecause.error ?? "")).toBeTruthy();
    const steps = screen.getByRole("table", { name: `${content.waterfall.title}: ${failed.request_id}` });
    expect(within(steps).getAllByRole("row")).toHaveLength(failed.spans.length + 1);
    expect(within(steps).getByRole("rowheader", { name: /SELECT auth_sessions/ })).toBeTruthy();
    expect(screen.getByText(content.waterfall.words.whole)).toBeTruthy();
    const lines = screen.getAllByRole("listitem").map((item) => item.textContent ?? "");
    expect(lines.findIndex((line) => line.includes("routing the call"))).toBeLessThan(lines.findIndex((line) => line.includes("refused the command")));
    expect(screen.getByText(/token=<redacted>/)).toBeTruthy();
  });

  it("opens the request id typed", async () => {
    const onopen = vi.fn();
    render(RequestView, { view: { kind: "asking" }, onopen });
    expect(screen.getByText(content.ask.title)).toBeTruthy();
    await userEvent.type(screen.getByRole("searchbox", { name: content.search.label }), "r-9f2c41aa08be71d3");
    await userEvent.click(screen.getByRole("button", { name: content.search.find }));
    expect(onopen).toHaveBeenCalledWith("r-9f2c41aa08be71d3");
  });

  it("says when a request is not kept, and when nothing was logged", () => {
    const { unmount } = render(RequestView, { view: { kind: "refused", id: "r-1", error: notKept } });
    expect(screen.getByText(content.refusals.request_not_kept ?? "")).toBeTruthy();
    unmount();
    render(RequestView, { view: { kind: "shown", answer: sampled } });
    expect(screen.getByText(content.lines.none)).toBeTruthy();
    expect(screen.getByText(content.noAccount)).toBeTruthy();
  });

  it("has words for every refusal its endpoint declares", () => {
    for (const code of observeRequestGet.refusals) expect(content.refusals[code], code).toBeTruthy();
  });
});
