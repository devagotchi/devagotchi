import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { content } from "../../content.ts";
import { dnsAppElsewhere, dnsRight, freshService, readyService } from "../../fixtures.ts";
import SetupView from "./SetupView.svelte";

const t = content.setup;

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
const order = ["ownership", "domain", "mail", "google", "github", "search", "signUp", "plans", "staff"];

/** Each step's id, in the order the list shows them, with the badge it carries. */
function steps() {
  return [...document.querySelectorAll<HTMLElement>("[data-step]")].map((step) => ({
    id: step.dataset.step,
    badge: step.querySelector(".badge")?.textContent?.trim() ?? null,
  }));
}

describe("SetupView", () => {
  it("lists the steps from the claim to starting for free, in order, each ready or to do", () => {
    render(SetupView, { view: { kind: "shown", service: freshService } });
    const shown = steps();
    expect(shown.map((step) => step.id)).toEqual(order);
    const badge = Object.fromEntries(shown.map((step) => [step.id, step.badge]));
    expect(badge).toMatchObject({
      ownership: t.ready,
      domain: t.todo,
      mail: t.ready,
      google: t.ready,
      github: t.todo,
      search: null,
      signUp: t.ready,
      plans: t.todo,
      staff: t.optional,
    });
    // Ready: the claim, the domain, email, Google, GitHub, who gets in and plans; search is a guide.
    expect(screen.getAllByText(t.progress(4, 7)).length).toBeGreaterThan(0);
  });

  it("names the page, says how far setup is, and says what a step is for only while it is to do", () => {
    render(SetupView, { view: { kind: "shown", service: freshService } });
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(t.title);
    expect(within(screen.getByRole("banner")).getByText(t.progress(4, 7))).toBeTruthy();
    expect(screen.getByText(t.items.plans.body)).toBeTruthy();
    expect(screen.queryByText(t.items.mail.body)).toBeNull();
  });

  it("sends who gets in to the waiting list, where the rule is set", async () => {
    const onnext = vi.fn();
    render(SetupView, { view: { kind: "shown", service: freshService }, onnext });
    await userEvent.click(screen.getByRole("button", { name: t.items.signUp.action }));
    expect(onnext).toHaveBeenCalledWith(content.paths.signups);
  });

  it("adds payments where the edition has Billing", () => {
    render(SetupView, { view: { kind: "shown", service: freshService }, billing: true });
    expect(steps().map((step) => step.id)).toContain("payments");
  });

  it("guides GitHub with the callback address to register, on sign-in's host once the domain is set", async () => {
    render(SetupView, { view: { kind: "shown", service: readyService } });
    await userEvent.click(screen.getByRole("button", { name: t.items.github.action }));
    const guide = screen.getByRole("dialog", { name: t.github.title });
    expect(within(guide).getByText(readyService.github_callback)).toBeTruthy();
    expect(within(guide).getByRole("link", { name: t.github.consoleLink }).getAttribute("href")).toBe("https://github.com/settings/developers");
  });

  it("gives the installer's command for this server's domain until the service has its own hosts", async () => {
    const onnext = vi.fn();
    render(SetupView, { view: { kind: "shown", service: freshService, dns: dnsRight }, onnext });
    expect(steps().find((step) => step.id === "domain")?.badge).toBe(t.todo);
    await userEvent.click(screen.getByRole("button", { name: t.items.domain.action }));
    const guide = screen.getByRole("dialog", { name: t.domain.title });
    expect(within(guide).getByText("sudo ./install.sh --domain app.example.com --hosts example.com")).toBeTruthy();
    expect(onnext).not.toHaveBeenCalled();
  });

  it("counts the domain ready once every one of its addresses is right at the DNS provider, as the DNS screen reads them", () => {
    const domain = () => steps().find((step) => step.id === "domain")?.badge;
    const { unmount } = render(SetupView, { view: { kind: "shown", service: readyService, dns: dnsRight } });
    expect(domain()).toBe(t.ready);
    unmount();
    const elsewhere = render(SetupView, { view: { kind: "shown", service: readyService, dns: dnsAppElsewhere } });
    expect(domain()).toBe(t.todo);
    elsewhere.unmount();
    // Not read (the page could not ask), or the provider not read: not known to be right.
    const unread = render(SetupView, { view: { kind: "shown", service: readyService } });
    expect(domain()).toBe(t.todo);
    unread.unmount();
    render(SetupView, { view: { kind: "shown", service: readyService, dns: { ...dnsRight, reading: "failed", hosts: dnsRight.hosts.map((host) => ({ ...host, state: null })) } } });
    expect(domain()).toBe(t.todo);
  });

  it("sends the domain's step to the DNS screen once the service has its own hosts", async () => {
    const onnext = vi.fn();
    render(SetupView, { view: { kind: "shown", service: readyService, dns: dnsAppElsewhere }, onnext });
    await userEvent.click(screen.getByRole("button", { name: t.items.domain.action }));
    expect(onnext).toHaveBeenCalledWith(content.paths.dns);
    expect(content.paths.dns).toBe("/cloud/settings/dns");
    expect(screen.queryByRole("dialog")).toBeNull();
  });

  it("guides search engines with the sitemap to submit and what the site already does", async () => {
    render(SetupView, { view: { kind: "shown", service: readyService } });
    await userEvent.click(screen.getByRole("button", { name: t.items.search.action }));
    const guide = screen.getByRole("dialog", { name: t.search.title });
    expect(within(guide).getByText("https://example.com/sitemap.xml")).toBeTruthy();
    expect(within(guide).getByText(t.search.already)).toBeTruthy();
    expect(within(guide).getByRole("link", { name: t.search.consoleLink })).toBeTruthy();
  });

  it("sends the claim's step to who runs the service", async () => {
    const onnext = vi.fn();
    render(SetupView, { view: { kind: "shown", service: freshService }, onnext });
    await userEvent.click(screen.getByRole("button", { name: t.items.ownership.action }));
    expect(onnext).toHaveBeenCalledWith(content.paths.staff);
  });
});
