import { fireEvent, render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it } from "vitest";
import type { SessionAnswer } from "../../api/generated/identity.ts";
import AppNav from "./AppNav.svelte";
import type { DomainMeta } from "./domain.ts";
import { PERMISSIONS } from "../../api/generated/access.ts";
import { BAR, domainsOf, menuOf, nav, PHONE, shownTo } from "./shell.ts";

const domains = domainsOf(import.meta.glob<{ meta: DomainMeta }>("./*/meta.ts", { eager: true }));
// The Ops domain and its Calls tab, by folder: their names are each edition's own (meta.ts), so a
// test names them from there, never as words.
const ops = domains.find((domain) => domain.folder === "ops")!;
const calls = ops.tabs.find((tab) => tab.folder === "calls")!;

// jsdom has no showModal(): open and close only set the attribute, as the browser does. Tests run
// under reduced motion (coldlight/testing/browser.ts), so the Go-to sheet opens and closes at once.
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

const customer: SessionAnswer = { builtin: false, needs_profile: false, signed_in: true, name: "Sam", staff: false, operator: false, settings: false, permissions: [], flags: { "notify.push": true, "connections.on": true }, entitlements: {} };
const operator: SessionAnswer = { builtin: false, needs_profile: false, signed_in: true, name: "Jesse", staff: true, operator: true, settings: true, permissions: [...PERMISSIONS], flags: { "notify.push": true, "connections.on": true }, entitlements: {} };
const signedOut: SessionAnswer = { builtin: false, needs_profile: false, signed_in: false, name: null, staff: false, operator: false, settings: false, permissions: [], flags: { "notify.push": true, "connections.on": true }, entitlements: {} };

const links = (name: string) => within(screen.getByRole("navigation", { name })).getAllByRole("link").map((link) => link.textContent);

async function openMenu() {
  // Named as the menu, then the initials it shows (UserMenu).
  await userEvent.click(screen.getByRole("button", { name: new RegExp(`^${nav.yourMenu}, `) }));
  return screen.getByRole("dialog");
}

describe("AppNav", () => {
  it("builds the navigation from every domain's meta.ts, in order, with no console in it", () => {
    const folders = domains.map((domain) => domain.folder);
    expect(folders).toContain("connections");
    expect(folders).not.toContain("tenancy");
    expect(folders.indexOf("machines")).toBeLessThan(folders.indexOf("connections"));
  });

  it("gives a customer their avatar menu: their account and signing out, no Cloud Admin", async () => {
    render(AppNav, { domains, session: customer, path: "/connections" });
    expect(links(nav.label)).toContain("Connections");
    const menu = await openMenu();
    expect(within(menu).getByText("Customer")).toBeTruthy();
    expect(within(menu).getByRole("link", { name: nav.account }).getAttribute("href")).toBe("/account");
    expect(within(menu).queryByRole("link", { name: /Cloud Admin/ })).toBeNull();
    expect(within(menu).queryByRole("link", { name: nav.settings })).toBeNull();
    expect(within(menu).getByRole("button", { name: nav.signOut }).closest("form")?.getAttribute("action")).toBe("/auth/logout");
  });

  it("leaves Connections out while staff have the module turned off", () => {
    render(AppNav, { domains, session: { ...customer, flags: { ...customer.flags, "connections.on": false } }, path: "/home" });
    expect(links(nav.label)).not.toContain("Connections");
  });

  it("gives an operator Cloud Admin first, then their account and the hub's settings", async () => {
    render(AppNav, { domains, session: operator, path: "/home" });
    const menu = await openMenu();
    expect(within(menu).getByText("Operator")).toBeTruthy();
    // One account that is staff and a customer: it says it is in its own dashboard now.
    expect(within(menu).getByText(nav.here)).toBeTruthy();
    expect(within(menu).getByRole("link", { name: /Cloud Admin/ }).getAttribute("href")).toBe("/cloud");
    expect(within(menu).getByRole("link", { name: nav.settings }).getAttribute("href")).toBe("/admin");
    expect(menuOf(operator).map((item) => item.label)).toEqual([nav.cloudAdmin.label, nav.account, nav.settings]);
  });

  it("offers sign-in when nobody is signed in", () => {
    render(AppNav, { domains, session: signedOut, path: "/connections" });
    expect(screen.getByRole("link", { name: nav.signIn }).getAttribute("href")).toBe("/auth/login");
  });
});

describe("AppNav on a phone", () => {
  const bar = () => screen.getByRole("navigation", { name: nav.bar });
  const more = () => within(bar()).getByRole("button", { name: nav.more });
  const tabs = () => within(bar()).getAllByRole("link").map((link) => link.textContent?.trim());

  async function openSheet() {
    await userEvent.click(more());
    return screen.getByRole("dialog", { name: nav.goTo });
  }

  it("puts the first four domains the person may see in the tab bar, in order, then More", () => {
    render(AppNav, { domains, session: customer, path: "/home" });
    const first = shownTo(domains, customer).slice(0, BAR);
    expect(tabs()).toEqual(first.map((domain) => domain.label));
    expect(within(bar()).getAllByRole("link").map((link) => link.getAttribute("href"))).toEqual(first.map((domain) => domain.href));
    expect(bar().lastElementChild).toBe(more());
    expect(more().getAttribute("aria-expanded")).toBe("false");
  });

  it("marks the current domain's tab, and only it, as the current page", () => {
    render(AppNav, { domains, session: customer, path: "/asks" });
    const current = within(bar()).getAllByRole("link").filter((link) => link.getAttribute("aria-current") === "page");
    expect(current.map((link) => link.textContent?.trim())).toEqual(["Asks"]);
  });

  it("marks More when the page is one of the places under it", () => {
    const { unmount } = render(AppNav, { domains, session: customer, path: "/connections" });
    expect(within(bar()).queryAllByRole("link").some((link) => link.hasAttribute("aria-current"))).toBe(false);
    expect(more().hasAttribute("data-here")).toBe(true);
    unmount();
    render(AppNav, { domains, session: customer, path: "/home" });
    expect(more().hasAttribute("data-here")).toBe(false);
  });

  it("shows a domain's count on its tab and reads it in the tab's name, and nothing for none", () => {
    render(AppNav, { domains, session: customer, path: "/home", counts: { asks: 3, home: 0, connections: 120 } });
    expect(within(bar()).getByRole("link", { name: nav.count.read("Asks", 3) }).textContent).toContain("3");
    expect(within(bar()).getByRole("link", { name: "Home" })).toBeTruthy();
    expect(within(bar()).getByRole("button", { name: nav.count.read(nav.more, 120) }).textContent).toContain("99+");
  });

  it("opens the Go-to sheet from More, with every domain, its tabs and the person's own places", async () => {
    render(AppNav, { domains, session: operator, path: "/ops/calls" });
    const sheet = await openSheet();
    expect(sheet.hasAttribute("open")).toBe(true);
    expect(more().getAttribute("aria-expanded")).toBe("true");
    for (const domain of shownTo(domains, operator)) {
      expect(within(sheet).getAllByRole("link", { name: domain.label }).length).toBeGreaterThan(0);
    }
    expect(within(sheet).getByRole("link", { name: calls.label }).getAttribute("aria-current")).toBe("page");
    expect(within(sheet).getByRole("link", { name: "Add a machine" }).getAttribute("href")).toBe("/machines/add");
    expect(within(sheet).getByRole("link", { name: /Cloud Admin/ }).getAttribute("href")).toBe("/cloud");
    expect(within(sheet).getByRole("link", { name: nav.settings }).getAttribute("href")).toBe("/admin");
    expect(within(sheet).getByRole("button", { name: nav.signOut }).closest("form")?.getAttribute("action")).toBe("/auth/logout");
  });

  it("closes the sheet by Escape", async () => {
    render(AppNav, { domains, session: customer, path: "/home" });
    const sheet = await openSheet();
    const cancel = new Event("cancel", { cancelable: true });
    await fireEvent(sheet, cancel);
    expect(sheet.hasAttribute("open")).toBe(false);
    expect(more().getAttribute("aria-expanded")).toBe("false");
  });

  it("closes the sheet when a place in it is chosen", async () => {
    render(AppNav, { domains, session: customer, path: "/home" });
    const sheet = await openSheet();
    const link = within(sheet).getByRole("link", { name: "Connections" });
    link.addEventListener("click", (event) => event.preventDefault());
    await userEvent.click(link);
    expect(sheet.hasAttribute("open")).toBe(false);
  });

  it("finds places by name as the person types, a tab by its domain's name too", async () => {
    render(AppNav, { domains, session: customer, path: "/home" });
    const sheet = await openSheet();
    await userEvent.type(within(sheet).getByRole("searchbox", { name: nav.find }), "conn");
    const results = within(sheet).getByRole("list", { name: nav.results("conn") });
    expect(within(results).getAllByRole("link").map((link) => link.textContent?.trim())).toEqual(["Connections"]);
    await userEvent.clear(within(sheet).getByRole("searchbox", { name: nav.find }));
    await userEvent.type(within(sheet).getByRole("searchbox", { name: nav.find }), ops.label);
    const found = within(sheet).getByRole("list", { name: nav.results(ops.label) });
    expect(within(found).getAllByRole("link").map((link) => link.querySelector(".row-label")?.textContent)).toEqual([
      ops.label,
      ...ops.tabs.map((tab) => tab.label),
    ]);
  });

  it("says so when nothing is called what the person typed", async () => {
    render(AppNav, { domains, session: customer, path: "/home" });
    const sheet = await openSheet();
    await userEvent.type(within(sheet).getByRole("searchbox", { name: nav.find }), "zebra");
    expect(within(sheet).getByRole("status").textContent).toBe(nav.none("zebra"));
    expect(within(sheet).queryByRole("list", { name: nav.results("zebra") })).toBeNull();
  });

  it("on a phone, goes to the next tab on a swipe left across the page, by pressing that tab", async () => {
    const matchMedia = window.matchMedia;
    const width = window.innerWidth;
    window.matchMedia = ((query: string) => ({ ...matchMedia(query), matches: query === PHONE || query.includes("reduce") })) as typeof window.matchMedia;
    Object.defineProperty(window, "innerWidth", { value: 390, configurable: true });
    const page = document.createElement("main");
    page.innerHTML = "<p>Asks</p>";
    document.body.append(page);
    try {
      render(AppNav, { domains, session: customer, path: "/asks", page });
      const pressed: string[] = [];
      bar().addEventListener("click", (event) => {
        event.preventDefault();
        pressed.push((event.target as Element).closest("a")?.getAttribute("href") ?? "");
      });
      const touch = (type: string, x: number, at: number) => {
        const event = new Event(type, { bubbles: true });
        Object.defineProperty(event, type === "touchend" ? "changedTouches" : "touches", { value: [{ clientX: x, clientY: 300 }] });
        if (type === "touchend") Object.defineProperty(event, "touches", { value: [] });
        Object.defineProperty(event, "timeStamp", { value: at });
        page.firstElementChild!.dispatchEvent(event);
      };
      touch("touchstart", 300, 0);
      touch("touchmove", 200, 100);
      touch("touchend", 80, 200);
      expect(pressed).toEqual([shownTo(domains, customer)[2]!.href]);
    } finally {
      window.matchMedia = matchMedia;
      Object.defineProperty(window, "innerWidth", { value: width, configurable: true });
      page.remove();
    }
  });

  it("goes to the first place found on Enter", async () => {
    render(AppNav, { domains, session: customer, path: "/home" });
    const sheet = await openSheet();
    const chosen: string[] = [];
    sheet.addEventListener("click", (event) => {
      const link = (event.target as Element).closest("a");
      if (link) {
        event.preventDefault();
        chosen.push(link.getAttribute("href") ?? "");
      }
    });
    await userEvent.type(within(sheet).getByRole("searchbox", { name: nav.find }), "notif{Enter}");
    expect(chosen).toEqual(["/notify"]);
  });
});
