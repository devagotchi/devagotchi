import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import ConnectView from "./ConnectView.svelte";
import { content } from "./content.ts";
import { answer, refused } from "./fixtures.ts";

describe("ConnectView", () => {
  it("says it is loading", () => {
    render(ConnectView, { view: { kind: "loading" } });
    expect(screen.getByRole("status").textContent).toBe(content.loading);
  });

  it("shows this hub's address and a tab for each surface that has a client", () => {
    render(ConnectView, { view: { kind: "ready", answer } });
    expect(screen.getByText(answer.mcp_url)).toBeTruthy();
    const tabs = screen.getAllByRole("tab").map((tab) => tab.textContent?.trim());
    expect(tabs).toEqual([content.surfaces.cli, content.surfaces.ide]);
  });

  it("gives the plugin's lines first, with this hub filled in", () => {
    render(ConnectView, { view: { kind: "ready", answer } });
    const panel = screen.getByRole("tabpanel");
    expect(within(panel).getByRole("heading", { name: "Claude Code" })).toBeTruthy();
    expect(within(panel).getByText(content.plugin)).toBeTruthy();
    expect(panel.textContent).toContain("Hub address, when it asks: https://hub.test");
  });

  it("explains a failure and offers to try again", async () => {
    const onretry = vi.fn();
    render(ConnectView, { view: { kind: "failed", error: refused }, onretry });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(refused.message);
    expect(alert.textContent).toContain(refused.next);
    await userEvent.click(screen.getByRole("button", { name: content.retry }));
    expect(onretry).toHaveBeenCalledOnce();
  });
});
