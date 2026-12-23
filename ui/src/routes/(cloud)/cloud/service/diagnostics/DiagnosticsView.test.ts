import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { flagsSet } from "../../../../../api/generated/flags.ts";
import { observeAdvancedSet, observeDebugSet, observeLevelsGet } from "../../../../../api/generated/observe.ts";
import DiagnosticsView from "./DiagnosticsView.svelte";
import { content } from "./content.ts";
import { busy, notYet, paused, readOnly } from "./fixtures.ts";

describe("DiagnosticsView", () => {
  it("shows each level with who turned it on and when it ends", () => {
    render(DiagnosticsView, { view: { kind: "shown", levels: busy } });
    expect(screen.getByText(content.service.sending("otlp-gateway-prod-eu-west-2.grafana.net", "Grafana Cloud"))).toBeTruthy();
    expect(screen.getByText(content.advanced.who("Sam Rivera (acct_4f0c2a9e71b3)", "Ana (support)", content.time("2026-12-24T14:00:00Z")))).toBeTruthy();
    expect(screen.getByText(content.debug.on("Jesse", content.time("2026-12-23T15:30:00Z")))).toBeTruthy();
    expect(screen.getAllByRole("listitem").some((item) => item.textContent?.includes("turned off by acct_support01"))).toBe(true);
  });

  it("turns each level on and off where the answer allows", async () => {
    const onservice = vi.fn();
    const onadvance = vi.fn();
    const ondebug = vi.fn();
    const { unmount } = render(DiagnosticsView, { view: { kind: "shown", levels: paused }, onservice, onadvance, ondebug });
    await userEvent.click(screen.getByRole("switch", { name: content.service.switch }));
    expect(onservice).toHaveBeenCalledWith(true);
    await userEvent.type(screen.getByRole("textbox", { name: content.advanced.account }), "acct_customer1");
    await userEvent.click(screen.getByRole("button", { name: content.advanced.turnOn }));
    expect(onadvance).toHaveBeenCalledWith("acct_customer1", true, 24);
    await userEvent.click(screen.getByRole("button", { name: content.debug.turnOn }));
    expect(ondebug).toHaveBeenCalledWith(true, 30);
    unmount();
    render(DiagnosticsView, { view: { kind: "shown", levels: busy }, onadvance, ondebug });
    await userEvent.click(screen.getByRole("button", { name: content.debug.turnOff }));
    expect(ondebug).toHaveBeenLastCalledWith(false);
    await userEvent.click(screen.getAllByRole("button", { name: content.advanced.turnOff })[0] as HTMLElement);
    expect(onadvance).toHaveBeenLastCalledWith("acct_4f0c2a9e71b3", false);
  });

  it("offers no control a role does not hold, and says why", () => {
    render(DiagnosticsView, { view: { kind: "shown", levels: readOnly } });
    expect(screen.queryByRole("switch")).toBeNull();
    expect(screen.queryByRole("button", { name: content.advanced.turnOn })).toBeNull();
    expect(screen.queryByRole("button", { name: content.debug.turnOn })).toBeNull();
    expect(screen.getByText(content.advanced.noPermission)).toBeTruthy();
    expect(screen.getByText(content.debug.noPermission)).toBeTruthy();
    expect(screen.getByText(content.service.noTarget)).toBeTruthy();
  });

  it("names a refusal in words, with words for every refusal its endpoints declare", () => {
    render(DiagnosticsView, { view: { kind: "refused", error: notYet } });
    expect(screen.getByText(content.refusals.not_available ?? "")).toBeTruthy();
    for (const endpoint of [observeLevelsGet, observeAdvancedSet, observeDebugSet, flagsSet]) {
      for (const code of endpoint.refusals) expect(content.refusals[code], `${endpoint.name} ${code}`).toBeTruthy();
    }
  });
});
