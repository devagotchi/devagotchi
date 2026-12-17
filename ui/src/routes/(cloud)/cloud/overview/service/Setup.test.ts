import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { content } from "../../content.ts";
import { freshService, readyService } from "../../fixtures.ts";
import Setup from "./Setup.svelte";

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

describe("Setup", () => {
  it("lists the steps from the claim to starting for free, in order, each ready or to do", () => {
    render(Setup, { service: freshService, billing: false });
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
    expect(screen.getByText(t.progress(4, 7))).toBeTruthy();
  });

  it("adds payments where the edition has Billing", () => {
    render(Setup, { service: freshService, billing: true });
    expect(steps().map((step) => step.id)).toContain("payments");
  });

  it("guides GitHub with the callback address to register, on sign-in's host once the domain is set", async () => {
    render(Setup, { service: readyService, billing: false });
    await userEvent.click(screen.getByRole("button", { name: t.items.github.action }));
    const guide = screen.getByRole("dialog", { name: t.github.title });
    expect(within(guide).getByText(readyService.github_callback)).toBeTruthy();
    expect(within(guide).getByRole("link", { name: t.github.consoleLink }).getAttribute("href")).toBe("https://github.com/settings/developers");
  });

  it("gives the installer's command for this server's domain until it is set, then the site", async () => {
    const { unmount } = render(Setup, { service: freshService, billing: false });
    await userEvent.click(screen.getByRole("button", { name: t.items.domain.action }));
    expect(screen.getByText("sudo ./install.sh --domain app.example.com --hosts example.com")).toBeTruthy();
    unmount();
    render(Setup, { service: readyService, billing: false });
    expect(steps().find((step) => step.id === "domain")?.badge).toBe(t.ready);
  });

  it("guides search engines with the sitemap to submit and what the site already does", async () => {
    render(Setup, { service: readyService, billing: false });
    await userEvent.click(screen.getByRole("button", { name: t.items.search.action }));
    const guide = screen.getByRole("dialog", { name: t.search.title });
    expect(within(guide).getByText("https://example.com/sitemap.xml")).toBeTruthy();
    expect(within(guide).getByText(t.search.already)).toBeTruthy();
    expect(within(guide).getByRole("link", { name: t.search.consoleLink })).toBeTruthy();
  });

  it("sends the claim's step to who runs the service", async () => {
    const onnext = vi.fn();
    render(Setup, { service: freshService, billing: false, onnext });
    await userEvent.click(screen.getByRole("button", { name: t.items.ownership.action }));
    expect(onnext).toHaveBeenCalledWith(content.paths.staff);
  });
});
