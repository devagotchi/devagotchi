import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import type { SessionAnswer } from "../../api/generated/identity.ts";
import AppNav from "./AppNav.svelte";
import type { DomainMeta } from "./domain.ts";
import { everyPermission } from "../(cloud)/section.ts";
import { domainsOf, menuOf, nav } from "./shell.ts";

const domains = domainsOf(import.meta.glob<{ meta: DomainMeta }>("./*/meta.ts", { eager: true }));

const customer: SessionAnswer = { signed_in: true, name: "Sam", staff: false, operator: false, settings: false, permissions: [] };
const operator: SessionAnswer = { signed_in: true, name: "Jesse", staff: true, operator: true, settings: true, permissions: everyPermission };
const signedOut: SessionAnswer = { signed_in: false, name: null, staff: false, operator: false, settings: false, permissions: [] };

const links = (name: string) => within(screen.getByRole("navigation", { name })).getAllByRole("link").map((link) => link.textContent);

async function openMenu() {
  await userEvent.click(screen.getByRole("button", { name: nav.yourMenu }));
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

  it("gives an operator Cloud Admin first, then their account and the hub's settings", async () => {
    render(AppNav, { domains, session: operator, path: "/home" });
    const menu = await openMenu();
    expect(within(menu).getByText("Operator")).toBeTruthy();
    expect(within(menu).getByRole("link", { name: /Cloud Admin/ }).getAttribute("href")).toBe("/cloud");
    expect(within(menu).getByRole("link", { name: nav.settings }).getAttribute("href")).toBe("/admin");
    expect(menuOf(operator).map((item) => item.label)).toEqual([nav.cloudAdmin.label, nav.account, nav.settings]);
  });

  it("offers sign-in when nobody is signed in", () => {
    render(AppNav, { domains, session: signedOut, path: "/connections" });
    expect(screen.getByRole("link", { name: nav.signIn }).getAttribute("href")).toBe("/auth/login");
  });
});
