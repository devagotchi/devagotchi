import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { ApiError } from "../../../../../api/call.ts";
import { opsInsightsGet } from "../../../../../api/generated/ops.ts";
import { sections } from "../../../sections.ts";
import InsightsView from "./InsightsView.svelte";
import { content } from "./content.ts";
import { off, week } from "./fixtures.ts";

describe("InsightsView", () => {
  it("draws every chart at once: the figures, the days, the way in, the apps, sign-ins, pages and sources", () => {
    render(InsightsView, { view: { kind: "shown", answer: week }, days: 7 });
    for (const label of Object.values(content.figures)) expect(screen.getByText(label)).toBeTruthy();
    for (const title of [content.daily.title, content.funnel.title, content.clients.title, content.signIns.title, content.pages.title, content.devices.title, content.sources.title]) {
      expect(screen.getAllByText(title).length).toBeGreaterThan(0);
    }
    expect(screen.getByRole("img", { name: `${content.clients.title}: ${content.clients.total(24)}` })).toBeTruthy();
    expect(screen.getByText("newsletter|email|launch")).toBeTruthy();
    expect(screen.getByText(content.kept(30), { exact: false })).toBeTruthy();
  });

  it("changes the range on a press, the chosen one marked", async () => {
    const onrange = vi.fn();
    render(InsightsView, { view: { kind: "shown", answer: week }, days: 7, onrange });
    const range = screen.getByRole("group", { name: content.range.label });
    expect(within(range).getByRole("button", { name: content.range.days(7) }).getAttribute("aria-pressed")).toBe("true");
    await userEvent.click(within(range).getByRole("button", { name: content.range.days(90) }));
    expect(onrange).toHaveBeenCalledWith(90);
  });

  it("says when the hub keeps no measurements, and where they are set", () => {
    render(InsightsView, { view: { kind: "shown", answer: off }, days: 30 });
    expect(screen.getByText(content.off.title)).toBeTruthy();
    expect(screen.getByRole("link", { name: content.settings.label }).getAttribute("href")).toBe("/admin#visits");
  });

  it("says plainly, in the hub's words, when the dashboards are not available here yet", () => {
    const words = "Activity's dashboards are not available on this hub yet.";
    render(InsightsView, { view: { kind: "refused", error: new ApiError("not_available", words, "Nothing to do.", 404) }, days: 30 });
    expect(screen.getByText(content.refusals.not_available!)).toBeTruthy();
    expect(screen.getByText(words)).toBeTruthy();
    expect(screen.queryByRole("alert")).toBeNull();
    expect(opsInsightsGet.flag).toBe("analytics.dashboards");
  });

  it("is Cloud Admin's Activity section, with words for every refusal its endpoint declares", () => {
    expect(sections.find((section) => section.folder === "insights")?.label).toBe("Activity");
    for (const code of opsInsightsGet.refusals) expect(content.refusals[code], code).toBeTruthy();
  });
});
