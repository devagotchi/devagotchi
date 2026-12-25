import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { connectorsList } from "../../../api/generated/client-catalog.ts";
import { identityAppsList, identitySessionGet } from "../../../api/generated/identity.ts";
import { machinesList } from "../../../api/generated/machines.ts";
import { opsTokensGet } from "../../../api/generated/ops.ts";
import { content } from "./content.ts";
import { catalog, fresh, halfway, NOW, offered, signedOut, working } from "./fixtures.ts";
import HomeView from "./HomeView.svelte";
import { meta } from "./meta.ts";
import { setUp, stepsOf, successRate } from "./state.ts";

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

const shown = (dashboard = fresh) => ({ view: { kind: "shown" as const, dashboard, at: NOW }, catalog: { kind: "closed" as const }, now: NOW });

describe("HomeView", () => {
  it("says it is reading the hub", () => {
    render(HomeView, { view: { kind: "loading" }, catalog: { kind: "closed" }, now: NOW });
    expect(screen.getByRole("status").textContent).toBe(content.loading);
  });

  it("sends someone signed out to sign in", async () => {
    const onpage = vi.fn();
    render(HomeView, { view: { kind: "refused", error: signedOut }, catalog: { kind: "closed" }, now: NOW, onpage });
    await userEvent.click(screen.getByRole("button", { name: content.signIn }));
    expect(onpage).toHaveBeenCalledWith(content.paths.signIn);
  });

  it("guides a new person from the first step, with nothing done", () => {
    render(HomeView, shown(fresh));
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(content.welcome("Sam"));
    const steps = screen.getAllByRole("listitem").filter((item) => item.dataset.step);
    expect(steps.map((step) => step.dataset.step)).toEqual(["connect", "machine", "run", "service"]);
    expect(steps[0]?.className).toContain("next");
    expect(screen.getByText(content.start.progress(0, 4))).toBeTruthy();
    expect(screen.getByText(content.machines.empty.title)).toBeTruthy();
    expect(screen.getByText(content.activity.empty.title)).toBeTruthy();
  });

  it("ticks off what is done and lifts the next step", () => {
    render(HomeView, shown(halfway));
    // Five steps on a hub that notifies: connect, machine, run, phone, and the optional service.
    expect(screen.getByText(content.start.progress(2, 5))).toBeTruthy();
    const run = screen.getAllByRole("listitem").find((item) => item.dataset.step === "run");
    expect(run?.className).toContain("next");
    expect(within(run as HTMLElement).getByRole("button", { name: content.start.steps.run.action })).toBeTruthy();
  });

  it("shows the figures, the tools used, the machines and the live feed once working", () => {
    render(HomeView, shown(working));
    expect(screen.queryByText(content.start.title)).toBeNull();
    expect(screen.getByText(content.start.allDone)).toBeTruthy();
    expect(screen.getByText(content.stats.machinesOf(1, 2))).toBeTruthy();
    expect(screen.getByText(content.stats.successRate(successRate(42, 2)))).toBeTruthy();
    expect(within(screen.getByRole("list", { name: content.tools.title })).getByText("read_file")).toBeTruthy();
    const machines = screen.getByRole("list", { name: content.machines.label });
    expect(within(machines).getByText(content.machines.status.offline as string)).toBeTruthy();
    expect(within(machines).getByText("Start it on that machine: devagotchi link start")).toBeTruthy();
    const feed = screen.getByRole("list", { name: content.activity.label });
    expect(within(feed).getAllByRole("listitem")).toHaveLength(6);
    expect(within(feed).getAllByText(content.activity.failed)).toHaveLength(1);
  });

  it("opens the guide, then a client's own steps with what to copy", async () => {
    const onguide = vi.fn();
    const { rerender } = render(HomeView, { ...shown(fresh), onguide });
    await userEvent.click(screen.getByRole("button", { name: content.start.steps.connect.action }));
    expect(onguide).toHaveBeenCalled();
    await rerender({ ...shown(fresh), onguide, catalog: { kind: "shown", catalog } });
    const dialog = screen.getByRole("dialog", { name: content.guide.title });
    expect(within(dialog).getByText(content.guide.surfaces.cli as string)).toBeTruthy();
    await userEvent.click(within(dialog).getByRole("button", { name: /Claude Code/ }));
    const steps = screen.getByRole("dialog", { name: "Claude Code" });
    expect(within(steps).getByText(catalog.connectors[1]?.command as string)).toBeTruthy();
    await userEvent.click(within(steps).getByRole("button", { name: content.guide.back }));
    await userEvent.click(within(screen.getByRole("dialog", { name: content.guide.title })).getByRole("button", { name: /Cursor/ }));
    expect(screen.getByText(content.guide.configAt("macOS", "~/.cursor/mcp.json"))).toBeTruthy();
  });

  it("offers a passkey and, once, the same login elsewhere, saying what it would send", async () => {
    const onpropagate = vi.fn();
    const onpage = vi.fn();
    render(HomeView, { view: { kind: "shown", dashboard: offered, at: NOW }, catalog: { kind: "closed" }, now: NOW, onpropagate, onpage });
    expect(screen.getByText(content.offers.passkey.title)).toBeTruthy();
    // The shared button, never a bare link (POA&M 195), leading to the account page's passkeys.
    expect(screen.queryByRole("link", { name: content.offers.passkey.action })).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: content.offers.passkey.action }));
    expect(onpage).toHaveBeenCalledWith(content.offers.passkey.path);
    expect(screen.getByText(content.offers.propagate.title)).toBeTruthy();
    expect(screen.getByText("sam@example.com")).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.offers.propagate.no }));
    expect(onpropagate).toHaveBeenCalledWith("no");
  });

  it("offers neither on a hub with no issuer, to an account with a passkey", () => {
    render(HomeView, { view: { kind: "shown", dashboard: working, at: NOW }, catalog: { kind: "closed" }, now: NOW });
    expect(screen.queryByText(content.offers.propagate.title)).toBeNull();
    expect(screen.queryByText(content.offers.passkey.title)).toBeNull();
  });

  it("offers first things to ask, naming an online machine", async () => {
    render(HomeView, shown(halfway));
    await userEvent.click(screen.getByRole("button", { name: content.start.steps.run.action }));
    const asks = screen.getByRole("dialog", { name: content.asks.title });
    expect(within(asks).getByText(content.asks.prompts("sam-laptop")[0] as string)).toBeTruthy();
  });
});

describe("the home steps", () => {
  it("count an AI connected by its app or by a call, and a command by a machine tool", () => {
    expect(stepsOf(fresh, content.machineTools)).toEqual({ connect: false, machine: false, run: false, phone: undefined, service: false });
    expect(stepsOf(halfway, content.machineTools)).toEqual({ connect: true, machine: true, run: false, phone: false, service: false });
    expect(stepsOf(working, content.machineTools)).toEqual({ connect: true, machine: true, run: true, phone: true, service: false });
  });

  it("count being told on a phone only where the hub notifies, and set up waits for it", () => {
    const silent = { ...working, push: { available: false, public_key: null, phones: 0 } };
    expect(stepsOf(silent, content.machineTools).phone).toBeUndefined();
    expect(setUp(stepsOf(silent, content.machineTools))).toBe(true);
    const untold = { ...working, push: { available: true, public_key: "k", phones: 0 } };
    expect(setUp(stepsOf(untold, content.machineTools))).toBe(false);
    expect(setUp(stepsOf(working, content.machineTools))).toBe(true);
  });

  it("leads to turning on notifications from the checklist", async () => {
    const onpage = vi.fn();
    render(HomeView, { ...shown(halfway), onpage });
    await userEvent.click(screen.getByRole("button", { name: content.start.steps.phone.action }));
    expect(onpage).toHaveBeenCalledWith(content.paths.notify);
  });

  it("is first in the navigation and reads only the engine's own endpoints", () => {
    expect(meta.order).toBe(0);
    expect([identitySessionGet.path, machinesList.path, opsTokensGet.path, identityAppsList.path, connectorsList.path]).toEqual([
      "/api/v1/identity/session",
      "/api/v1/machines",
      "/api/v1/ops/tokens",
      "/api/v1/identity/apps",
      "/api/v1/connectors",
    ]);
  });
});
