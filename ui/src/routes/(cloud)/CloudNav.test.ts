import { render, screen, within } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import CloudNav from "./CloudNav.svelte";
import { cloud } from "./cloud.ts";
import { everyPermission, opens, sectionsFor, type Permission } from "./section.ts";
import { sections } from "./sections.ts";

describe("CloudNav", () => {
  it("builds the sections from every section folder's meta.ts, in order, pages nested", () => {
    expect(sections.map((section) => section.folder)).toEqual(["overview", "insights", "customers", "revenue", "settings"]);
    expect(sections[0]?.href).toBe("/cloud/overview/service");
    expect(sections.find((section) => section.folder === "customers")?.pages.map((page) => page.href)).toEqual([
      "/cloud/customers/accounts",
      "/cloud/customers/staff",
    ]);
    // Settings starts with its own pages (Providers, Service, Updates, DNS); a page the engine
    // serves names its own address.
    const [providers, service, updates, dns, signIn] = sections.find((section) => section.folder === "settings")?.pages ?? [];
    expect(providers?.href).toBe("/cloud/settings/providers");
    expect(providers?.external).toBe(false);
    expect(service?.href).toBe("/cloud/settings/service");
    expect(service?.external).toBe(false);
    expect(updates?.href).toBe("/cloud/settings/updates");
    expect(updates?.external).toBe(false);
    expect(dns?.href).toBe("/cloud/settings/dns");
    expect(dns?.external).toBe(false);
    expect(dns?.access).toBe("service:read");
    expect(signIn?.href).toBe("/admin#sign-in");
    expect(signIn?.external).toBe(true);
  });

  it("marks the section and the page a person is on", () => {
    render(CloudNav, { sections, path: "/cloud/customers/staff" });
    const menu = screen.getByRole("navigation", { name: cloud.menu });
    const pages = within(menu).getByRole("list", { name: cloud.pagesOf("Customers") });
    expect(within(pages).getByRole("link", { name: "Staff" }).getAttribute("aria-current")).toBe("page");
    expect(within(pages).getByRole("link", { name: "Accounts" }).getAttribute("aria-current")).toBeNull();
    expect(menu.querySelector("[data-current]")?.textContent).toContain("Customers");
  });

  it("marks a section of one page as the page itself", () => {
    render(CloudNav, { sections, path: "/cloud/overview/service" });
    expect(screen.getByRole("link", { name: "Overview" }).getAttribute("aria-current")).toBe("page");
  });

  it("shows a person only the pages their permissions open, each section going to its first", () => {
    const staff = (permissions: Permission[]) => ({ staff: true, permissions });
    const operator = sectionsFor(sections, staff(everyPermission));
    expect(operator.map((section) => section.folder)).toEqual(sections.map((section) => section.folder));
    // The Billing role: the service, its updates and its DNS (read), customers to read, revenue
    // and measurements; no staff list, no providers, no hub settings.
    const billing = sectionsFor(sections, staff(["service:read", "customers:read", "plans:manage", "billing:read", "billing:manage", "insights:read"]));
    expect(billing.map((section) => section.folder)).toEqual(["overview", "insights", "customers", "revenue", "settings"]);
    expect(billing.find((section) => section.folder === "customers")?.pages.map((page) => page.folder)).toEqual(["accounts"]);
    const settings = billing.find((section) => section.folder === "settings");
    expect(settings?.pages.map((page) => page.folder)).toEqual(["service", "updates", "dns"]);
    expect(settings?.href).toBe("/cloud/settings/service");
    // Someone not on staff sees none, whatever the session lists.
    expect(sectionsFor(sections, { staff: false, permissions: everyPermission })).toEqual([]);
    expect(sectionsFor(sections, undefined)).toEqual([]);
  });

  it("says whether a page opens for a session; a path that is no page is the engine's to answer", () => {
    const support = { staff: true, permissions: ["service:read", "customers:read", "staff:read"] as Permission[] };
    expect(opens(sections, "/cloud/customers/staff", support)).toBe(true);
    expect(opens(sections, "/cloud/revenue/plans", support)).toBe(false);
    expect(opens(sections, "/cloud/settings/providers", support)).toBe(false);
    expect(opens(sections, "/cloud/nowhere", support)).toBe(true);
    expect(opens(sections, "/cloud/overview/service", undefined)).toBe(false);
  });
});
