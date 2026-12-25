import { render, screen, within } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import CloudNav from "./CloudNav.svelte";
import { cloud } from "./cloud.ts";
import { PERMISSIONS } from "../../api/generated/access.ts";
import type { Permission } from "../../api/generated/identity.ts";
import { navAt, opens, sectionsFor, sectionsOf, type SectionMeta } from "./section.ts";
import { sections } from "./sections.ts";

const staff = (permissions: readonly Permission[], flags: Record<string, boolean | string> = { "notify.push": true }) => ({
  staff: true,
  permissions: [...permissions],
  flags,
});
const everyPermission = PERMISSIONS;

describe("CloudNav", () => {
  it("builds the sections from every section folder's meta.ts, in order, each with its pages", () => {
    expect(sections.map((section) => section.folder)).toEqual(["overview", "signups", "requests", "customers", "revenue", "insights", "content", "site", "installation", "service", "settings"]);
    expect(sections.map((section) => section.label)).toEqual(["Overview", "Sign-ups", "Requests", "Customers", "Revenue", "Activity", "Content", "Site", "Installation", "Service", "Settings"]);
    // Content: the site's posts, guides, help and videos, each kind's tab its own address.
    expect(sections.find((section) => section.folder === "content")?.pages.map((page) => page.href)).toEqual([
      "/cloud/content/posts",
      "/cloud/content/guides",
      "/cloud/content/help",
      "/cloud/content/videos",
    ]);
    // Site: the public pages' words for search engines, then what search engines read of the site.
    expect(sections.find((section) => section.folder === "site")?.pages.map((page) => page.href)).toEqual(["/cloud/site/pages", "/cloud/site/search"]);
    expect(sections[0]?.href).toBe("/cloud/overview/service");
    expect(sections[0]?.pages.map((page) => page.href)).toEqual(["/cloud/overview/service", "/cloud/overview/setup"]);
    expect(sections.find((section) => section.folder === "signups")?.pages.map((page) => page.href)).toEqual(["/cloud/signups/waiting", "/cloud/signups/invites"]);
    expect(sections.find((section) => section.folder === "customers")?.pages.map((page) => page.href)).toEqual([
      "/cloud/customers/accounts",
      "/cloud/customers/customer",
      "/cloud/customers/add",
      "/cloud/customers/staff",
      "/cloud/customers/roles",
    ]);
    // Settings starts with its own pages (Service, Providers, DNS records, Domains, Updates, Flags, Database,
    // Sign-up fields); a page the engine serves names its own address.
    const [service, providers, dns, domains, updates, flags, database, fields, signIn] = sections.find((section) => section.folder === "settings")?.pages ?? [];
    expect(service?.href).toBe("/cloud/settings/service");
    expect(service?.external).toBe(false);
    expect(providers?.href).toBe("/cloud/settings/providers");
    expect(providers?.external).toBe(false);
    expect(dns?.href).toBe("/cloud/settings/dns");
    expect(dns?.external).toBe(false);
    expect(dns?.access).toBe("service:read");
    expect(domains?.href).toBe("/cloud/settings/domains");
    expect(domains?.external).toBe(false);
    expect(domains?.access).toBe("service:read");
    expect(updates?.href).toBe("/cloud/settings/updates");
    expect(updates?.external).toBe(false);
    expect(flags?.href).toBe("/cloud/settings/flags");
    expect(flags?.access).toBe("service:read");
    expect(database?.href).toBe("/cloud/settings/database");
    expect(database?.access).toBe("service:read");
    expect(fields?.href).toBe("/cloud/settings/fields");
    expect(fields?.access).toBe("service:read");
    expect(signIn?.href).toBe("/admin#sign-in");
    expect(signIn?.external).toBe(true);
  });

  it("lists the sections alone, each going to its first page, and marks the one a person is in", () => {
    render(CloudNav, { sections, path: "/cloud/customers/staff" });
    const rail = screen.getByRole("navigation", { name: cloud.menu });
    const links = within(rail).getAllByRole("link");
    expect(links.map((link) => link.textContent?.trim())).toEqual(sections.map((section) => section.label));
    expect(within(rail).queryByRole("link", { name: "Staff" })).toBeNull();
    const customers = within(rail).getByRole("link", { name: "Customers" });
    expect(customers.getAttribute("href")).toBe("/cloud/customers/accounts");
    expect(customers.getAttribute("aria-current")).toBe("location");
    expect(within(rail).getByRole("link", { name: "Overview" }).hasAttribute("aria-current")).toBe(false);
  });

  it("marks a section as the page itself on its first page", () => {
    render(CloudNav, { sections, path: "/cloud/overview/service" });
    expect(screen.getByRole("link", { name: "Overview" }).getAttribute("aria-current")).toBe("page");
  });

  it("shows a person only the pages their permissions open, each section going to its first", () => {
    const operator = sectionsFor(sections, staff(everyPermission));
    expect(operator.map((section) => section.folder)).toEqual(sections.map((section) => section.folder));
    // The Billing role: the service, its DNS, its names, its updates and its email (read), customers to
    // read, revenue and measurements; no staff list, no providers, no hub settings.
    const billing = sectionsFor(sections, staff(["service:read", "customers:read", "plans:manage", "billing:read", "billing:manage", "insights:read"]));
    expect(billing.map((section) => section.folder)).toEqual(["overview", "signups", "customers", "revenue", "insights", "installation", "service", "settings"]);
    expect(billing.find((section) => section.folder === "customers")?.pages.map((page) => page.folder)).toEqual(["accounts", "customer"]);
    const settings = billing.find((section) => section.folder === "settings");
    expect(settings?.pages.map((page) => page.folder)).toEqual(["service", "dns", "domains", "updates", "flags", "database", "fields", "email"]);
    expect(settings?.href).toBe("/cloud/settings/service");
    // Someone not on staff sees none, whatever the session lists.
    expect(sectionsFor(sections, { ...staff(everyPermission), staff: false })).toEqual([]);
    expect(sectionsFor(sections, undefined)).toEqual([]);
  });

  it("leaves out a page behind a flag the one answer has off, whatever the permissions", () => {
    // No section is behind a release flag today: one made for the test.
    const meta: SectionMeta = { label: "Phones", order: 1, icon: "bell", access: "service:read", flag: "notify.push", pages: { push: { label: "Push", order: 1 } } };
    const flagged = sectionsOf({ "./cloud/phones/meta.ts": { meta } });
    expect(sectionsFor(flagged, staff(everyPermission, { "notify.push": false }))).toEqual([]);
    expect(opens(flagged, "/cloud/phones/push", staff(everyPermission, {}))).toBe(false);
    expect(opens(flagged, "/cloud/phones/push", staff(everyPermission))).toBe(true);
  });

  it("says whether a page opens for a session; a path that is no page is the engine's to answer", () => {
    const support = staff(["service:read", "customers:read", "staff:read"]);
    expect(opens(sections, "/cloud/customers/staff", support)).toBe(true);
    expect(opens(sections, "/cloud/customers/roles", support)).toBe(true);
    expect(opens(sections, "/cloud/customers/roles", staff(["service:read", "customers:read"]))).toBe(false);
    expect(opens(sections, "/cloud/signups/waiting", support)).toBe(true);
    expect(opens(sections, "/cloud/revenue/plans", support)).toBe(false);
    expect(opens(sections, "/cloud/settings/providers", support)).toBe(false);
    expect(opens(sections, "/cloud/nowhere", support)).toBe(true);
    expect(opens(sections, "/cloud/overview/service", undefined)).toBe(false);
  });
});

describe("a page's tabs (navAt)", () => {
  it("are its section's pages, each its own address, the page shown current", () => {
    const nav = navAt(sectionsFor(sections, staff(everyPermission)), "/cloud/settings/dns");
    expect(nav?.section).toBe("Settings");
    expect(nav?.label).toBe(cloud.pagesOf("Settings"));
    expect(nav?.tabs.map((tab) => tab.href)).toEqual([
      "/cloud/settings/service",
      "/cloud/settings/providers",
      "/cloud/settings/dns",
      "/cloud/settings/domains",
      "/cloud/settings/updates",
      "/cloud/settings/flags",
      "/cloud/settings/database",
      "/cloud/settings/fields",
      "/admin#sign-in",
      "/cloud/settings/email",
      "/admin#analytics",
      "/admin",
    ]);
    expect(nav?.tabs.filter((tab) => tab.current).map((tab) => tab.label)).toEqual(["DNS records"]);
    expect(nav?.tabs.find((tab) => tab.id === "sign-in")?.external).toBe(true);
    expect(nav?.tabs.find((tab) => tab.id === "email")?.external).toBe(false);
    expect(nav?.tabs.find((tab) => tab.id === "dns")?.external).toBe(false);
  });

  it("leave out a page the person may not open", () => {
    const support = sectionsFor(sections, staff(["service:read", "customers:read"]));
    expect(navAt(support, "/cloud/customers/accounts")?.tabs.map((tab) => tab.id)).toEqual(["accounts", "customer"]);
    expect(navAt(support, "/cloud/settings/service")?.tabs.map((tab) => tab.id)).toEqual(["service", "dns", "domains", "updates", "flags", "database", "fields", "email"]);
    // A section they may not open at all gives no tabs.
    expect(navAt(support, "/cloud/revenue/plans")).toBeUndefined();
  });

  it("are none outside a section", () => {
    expect(navAt(sections, "/cloud")).toBeUndefined();
    expect(navAt(sections, "/home")).toBeUndefined();
  });
});
