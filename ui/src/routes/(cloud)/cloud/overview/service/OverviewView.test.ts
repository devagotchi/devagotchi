import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { tenancyUsageGet } from "../../../../../api/generated/tenancy.ts";
import { content } from "../../content.ts";
import { comped, console, dnsRight, freshService, notFound, readyService, unmetered, usage, waiting } from "../../fixtures.ts";
import { sections } from "../../../sections.ts";
import OverviewView from "./OverviewView.svelte";

const t = content.overview;

describe("OverviewView", () => {
  it("says it is reading the service", () => {
    render(OverviewView, { view: { kind: "loading" } });
    expect(screen.getByRole("status").textContent).toBe(t.loading);
  });

  it("shows the customers, the calls and who waits, with the way to let them in", async () => {
    const onnext = vi.fn();
    render(OverviewView, { view: { kind: "shown", console, usage }, onnext });
    const figures = Object.fromEntries(
      [...document.querySelectorAll(".stat")].map((stat) => [stat.querySelector("dt")?.textContent, stat.querySelector("dd")?.textContent]),
    );
    expect(figures[t.tiles.customers]).toBe("2");
    expect(figures[t.tiles.waiting]).toBe("1");
    expect(figures[t.tiles.comped]).toBe("1");
    expect(figures[t.tiles.calls(30)]).toBe("1,240");
    expect(figures[t.tiles.active(30)]).toBe("2");
    expect(screen.getByText(t.waitingAction(1))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t.openWaiting }));
    expect(onnext).toHaveBeenCalledWith(content.paths.signups);
  });

  it("is the Summary page, with how far setup is and the way to finish it", async () => {
    const onnext = vi.fn();
    render(OverviewView, { view: { kind: "shown", console, usage, service: freshService }, onnext });
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(t.title);
    expect(screen.getByText(t.setupLeft(4, 7))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t.continueSetup }));
    expect(onnext).toHaveBeenCalledWith(content.paths.setup);
    // The steps themselves are the Setup page's.
    expect(document.querySelector("[data-step]")).toBeNull();
  });

  it("says nothing of setup once every step is ready", () => {
    render(OverviewView, { view: { kind: "shown", console, usage, service: readyService, dns: dnsRight } });
    expect(screen.queryByRole("button", { name: t.continueSetup })).toBeNull();
  });

  it("draws the plan mix, the busiest tools and the most active customer first", () => {
    render(OverviewView, { view: { kind: "shown", console, usage } });
    expect(screen.getByRole("img", { name: `${t.plans.title}: 2` })).toBeTruthy();
    expect(screen.getByText("Pro")).toBeTruthy();
    expect(within(screen.getByRole("list", { name: t.tools.title })).getByText("read_file")).toBeTruthy();
    const top = within(screen.getByRole("list", { name: t.top.label })).getAllByRole("listitem");
    expect(top[0]?.textContent).toContain(comped.tenant);
    expect(top[1]?.textContent).toContain(waiting.tenant);
  });

  it("reads usage again over another range", async () => {
    const onrange = vi.fn();
    render(OverviewView, { view: { kind: "shown", console, usage }, onrange });
    await userEvent.selectOptions(screen.getByLabelText(t.range), "7");
    expect(onrange).toHaveBeenCalledWith(7);
  });

  it("says so when the hub does not count calls", () => {
    render(OverviewView, { view: { kind: "shown", console, usage: unmetered } });
    expect(screen.getAllByText(t.notMetered).length).toBeGreaterThan(0);
  });

  it("is refused to anyone who is not staff", () => {
    render(OverviewView, { view: { kind: "refused", error: notFound } });
    expect(screen.getByText(notFound.message)).toBeTruthy();
  });

  it("is Cloud Admin's first page, reading the engine's usage", () => {
    expect(sections[0]?.href).toBe("/cloud/overview/service");
    expect(tenancyUsageGet.path).toBe("/api/v1/tenancy/usage");
  });
});
