import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { ApiError } from "../../../../../api/call.ts";
import { opsInstallsGet } from "../../../../../api/generated/ops.ts";
import { sections } from "../../../sections.ts";
import InstallsView from "./InstallsView.svelte";
import { content } from "./content.ts";
import { none, off, week } from "./fixtures.ts";

describe("InstallsView", () => {
  it("draws the figures, the installs over time, their shares, tools, errors and one row an install", () => {
    render(InstallsView, { view: { kind: "shown", answer: week }, days: 7 });
    for (const label of Object.values(content.figures)) expect(screen.getAllByText(label).length).toBeGreaterThan(0);
    for (const title of [content.charts.channels.title, content.charts.platforms.title, content.charts.builds.title, content.shares.builds, content.shares.editions, content.tools.title, content.errors.title]) {
      expect(screen.getAllByText(title).length).toBeGreaterThan(0);
    }
    const table = screen.getByRole("table", { name: content.table.caption });
    expect(within(table).getByText("3f9a01c2")).toBeTruthy();
    expect(screen.getByText(content.table.words.results(10, 10))).toBeTruthy();
    expect(screen.getAllByText("not_granted").length).toBeGreaterThan(0);
  });

  it("narrows the installs with a chip and changes the range on a press", async () => {
    const onrange = vi.fn();
    render(InstallsView, { view: { kind: "shown", answer: week }, days: 7, onrange });
    await userEvent.click(screen.getByRole("button", { name: new RegExp(content.table.chips.main) }));
    expect(screen.getByText(content.table.words.results(4, 10))).toBeTruthy();
    const range = screen.getByRole("group", { name: content.range.label });
    expect(within(range).getByRole("button", { name: content.range.days(7) }).getAttribute("aria-pressed")).toBe("true");
    await userEvent.click(within(range).getByRole("button", { name: content.range.days(90) }));
    expect(onrange).toHaveBeenCalledWith(90);
  });

  it("says when the hub takes no reports, and when none has come yet", () => {
    const { unmount } = render(InstallsView, { view: { kind: "shown", answer: off }, days: 30 });
    expect(screen.getByText(content.off.title)).toBeTruthy();
    unmount();
    render(InstallsView, { view: { kind: "shown", answer: none }, days: 7 });
    expect(screen.getByText(content.table.empty)).toBeTruthy();
  });

  it("names a refusal in words", () => {
    render(InstallsView, { view: { kind: "refused", error: new ApiError("not_permitted", "No.", undefined, 403) }, days: 30 });
    expect(screen.getByText(content.refusals.not_permitted ?? "")).toBeTruthy();
  });

  it("is Cloud Admin's Installation section, with words for every refusal its endpoint declares", () => {
    const installation = sections.find((section) => section.folder === "installation");
    expect(installation?.label).toBe("Installation");
    expect(installation?.pages.map((page) => page.href)).toEqual(["/cloud/installation/installs"]);
    expect(installation?.pages[0]?.access).toBe("service:read");
    for (const code of opsInstallsGet.refusals) expect(content.refusals[code], code).toBeTruthy();
  });
});
