import { render, screen, within } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import type { SessionAnswer } from "../../api/generated/identity.ts";
import AppNav from "./AppNav.svelte";
import type { DomainMeta } from "./domain.ts";
import { domainsOf, nav } from "./shell.ts";

const domains = domainsOf(import.meta.glob<{ meta: DomainMeta }>("./*/meta.ts", { eager: true }));

const customer: SessionAnswer = { signed_in: true, name: "Sam", staff: false, operator: false, settings: false };
const operator: SessionAnswer = { signed_in: true, name: "Jesse", staff: true, operator: true, settings: true };
const signedOut: SessionAnswer = { signed_in: false, name: null, staff: false, operator: false, settings: false };

const links = (name: string) => within(screen.getByRole("navigation", { name })).getAllByRole("link").map((link) => link.textContent);

describe("AppNav", () => {
  it("builds the navigation from every domain's meta.ts, in order", () => {
    const folders = domains.map((domain) => domain.folder);
    expect(folders).toContain("connections");
    expect(folders).toContain("tenancy");
    expect(folders.indexOf("machines")).toBeLessThan(folders.indexOf("connections"));
    expect(domains.find((domain) => domain.folder === "tenancy")?.href).toBe("/tenancy/overview");
  });

  it("shows a customer every domain but the staff's, and their account", () => {
    render(AppNav, { domains, session: customer, path: "/connections" });
    const shown = links(nav.label);
    expect(shown).toContain("Connections");
    expect(shown).not.toContain("Operator");
    expect(screen.getByText(nav.signedInAs("Sam"))).toBeTruthy();
    expect(screen.getByRole("link", { name: nav.account }).getAttribute("href")).toBe("/account");
    expect(screen.queryByRole("link", { name: nav.settings })).toBeNull();
  });

  it("shows an operator the console, its tabs where they are, and the hub's settings", () => {
    render(AppNav, { domains, session: operator, path: "/tenancy/staff" });
    expect(links(nav.label)).toContain("Operator");
    expect(screen.getByRole("link", { name: "Operator" }).getAttribute("aria-current")).toBe("page");
    expect(links(nav.tabs("Operator"))).toEqual(["Overview", "Customers", "Plans & prices", "Staff"]);
    expect(screen.getByRole("link", { name: "Staff" }).getAttribute("aria-current")).toBe("page");
    expect(screen.getByRole("link", { name: nav.settings }).getAttribute("href")).toBe("/admin");
  });

  it("offers sign-in when nobody is signed in", () => {
    render(AppNav, { domains, session: signedOut, path: "/connections" });
    expect(screen.getByRole("link", { name: nav.signIn }).getAttribute("href")).toBe("/auth/login");
  });
});
