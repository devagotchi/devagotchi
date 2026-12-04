import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import DevStatsDrawer from "./DevStatsDrawer.svelte";
import { content } from "./content.ts";
import { on, tokens } from "./fixtures.ts";

describe("DevStatsDrawer", () => {
  it("names the build and lists each call's id and hops when opened", async () => {
    render(DevStatsDrawer, { stats: on, calls: tokens.recent });
    const summary = screen.getByText(content.drawer.summary(on.build, tokens.recent.length));
    await userEvent.click(summary);
    const list = screen.getByRole("list", { name: content.drawer.label });
    const [newest] = tokens.recent;
    if (!newest) throw new Error("the fixture has calls");
    expect(list.textContent).toContain(newest.request_id);
    expect(list.textContent).toContain("hub 20.0 ms");
    expect(screen.getByRole("link", { name: content.drawer.open }).getAttribute("href")).toBe(content.paths.here);
  });

  it("says when there was no call", () => {
    render(DevStatsDrawer, { stats: on, calls: [] });
    expect(screen.getByText(content.drawer.none)).toBeTruthy();
  });
});
