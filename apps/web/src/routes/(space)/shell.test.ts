import { describe, expect, it } from "vitest";
import type { SessionAnswer } from "../../api/generated/identity.ts";
import { barOf, BAR, currentOf, find, gated, nav, navOf, neighbourOf, opensIn, placesOf, shownTo, type NavDomain } from "./shell.ts";

const domain = (folder: string, label: string, tabs: string[] = []): NavDomain => ({
  folder,
  label,
  icon: "dot",
  href: tabs[0] ? `/${folder}/${tabs[0]}` : `/${folder}`,
  requires: {},
  tabs: tabs.map((tab) => ({ folder: tab, label: tab[0]!.toUpperCase() + tab.slice(1), href: `/${folder}/${tab}`, requires: {} })),
});

const shown = [
  domain("home", "Home"),
  domain("asks", "Asks"),
  domain("agenticff", "Projects"),
  domain("machines", "Machines", ["add"]),
  domain("connections", "Connections"),
  domain("ops", "Ops", ["tokens", "calls"]),
];

const customer: SessionAnswer = {
  builtin: false,
  needs_profile: false,
  signed_in: true,
  name: "Sam",
  staff: false,
  operator: false,
  settings: false,
  permissions: [],
  flags: { "notify.push": true, "connections.on": true },
  entitlements: {},
};
const signedOut: SessionAnswer = { ...customer, signed_in: false, name: null, flags: {} };

describe("the phone's tab bar", () => {
  it("holds the first four domains, and the rest go under More", () => {
    expect(BAR).toBe(4);
    const { tabs, more } = barOf(shown);
    expect(tabs.map((each) => each.folder)).toEqual(["home", "asks", "agenticff", "machines"]);
    expect(more.map((each) => each.folder)).toEqual(["connections", "ops"]);
  });

  it("finds the domain a path is in, and no other that only starts the same", () => {
    expect(currentOf(shown, "/ops/calls")?.folder).toBe("ops");
    expect(currentOf(shown, "/asks")?.folder).toBe("asks");
    expect(currentOf([domain("ask", "Ask"), ...shown], "/asks/7")?.folder).toBe("asks");
    expect(currentOf(shown, "/account")).toBeUndefined();
  });

  it("swipes to the neighbouring tab from a tab's own page, and nowhere past the ends or from deeper pages", () => {
    const { tabs } = barOf(shown);
    expect(neighbourOf(tabs, "/asks", "next")?.folder).toBe("agenticff");
    expect(neighbourOf(tabs, "/asks", "prev")?.folder).toBe("home");
    expect(neighbourOf(tabs, "/machines/add", "prev")?.folder).toBe("agenticff");
    expect(neighbourOf(tabs, "/home", "prev")).toBeUndefined();
    expect(neighbourOf(tabs, "/machines/add", "next")).toBeUndefined();
    expect(neighbourOf(tabs, "/asks/7", "next")).toBeUndefined();
    expect(neighbourOf(tabs, "/connections", "next")).toBeUndefined();
  });
});

describe("the Go-to sheet's places", () => {
  it("lists each domain followed by its tabs, then the person's own places and signing out", () => {
    const places = placesOf(shown, customer);
    expect(places.map((place) => place.label)).toEqual([
      "Home",
      "Asks",
      "Projects",
      "Machines",
      "Add",
      "Connections",
      "Ops",
      "Tokens",
      "Calls",
      nav.account,
      nav.signOut,
    ]);
    expect(places.find((place) => place.label === "Calls")).toMatchObject({ kind: "tab", group: "Ops", href: "/ops/calls" });
    expect(places.at(-1)).toMatchObject({ kind: "sign-out", href: nav.paths.signOut });
    expect(new Set(places.map((place) => place.key)).size).toBe(places.length);
  });

  it("offers signing in to someone signed out, and nothing of the person's while it is asked", () => {
    expect(placesOf(shown, signedOut).at(-1)).toMatchObject({ label: nav.signIn, href: nav.paths.signIn });
    expect(placesOf(shown, undefined).every((place) => place.kind === "domain" || place.kind === "tab")).toBe(true);
  });

  it("finds places by every word of their name, without minding case or accents", () => {
    const places = placesOf(shown, customer);
    expect(find(places, "CONN").map((place) => place.label)).toEqual(["Connections"]);
    expect(find(places, "  ").length).toBe(places.length);
    expect(find(places, "ops").map((place) => place.label)).toEqual(["Ops", "Tokens", "Calls"]);
    expect(find(places, "ops calls").map((place) => place.label)).toEqual(["Calls"]);
    expect(find(places, "prójects").map((place) => place.label)).toEqual(["Projects"]);
    expect(find(places, "zebra")).toEqual([]);
  });
});

describe("a page's tabs (navOf)", () => {
  it("are its domain's tabs, each its own address, the page shown current", () => {
    const tabs = navOf(shown, "/ops/calls");
    expect(tabs?.section).toBe("Ops");
    expect(tabs?.label).toBe(nav.tabs("Ops"));
    expect(tabs?.tabs.map((tab) => tab.href)).toEqual(["/ops/tokens", "/ops/calls"]);
    expect(tabs?.tabs.filter((tab) => tab.current).map((tab) => tab.id)).toEqual(["calls"]);
  });

  it("name the domain of a page with no tabs, and are none outside a domain", () => {
    expect(navOf(shown, "/home")).toEqual({ section: "Home", label: nav.tabs("Home"), tabs: [] });
    expect(navOf(shown, "/account")).toBeUndefined();
  });

  it("are none for a domain the person may not see", () => {
    const staffOnly: NavDomain = { ...domain("tenancy", "Customers", ["customers", "staff"]), requires: { access: "customers:read" } };
    expect(navOf(shownTo([...shown, staffOnly], customer), "/tenancy/staff")).toBeUndefined();
    expect(navOf(shownTo([...shown, staffOnly], { ...customer, permissions: ["customers:read"] }), "/tenancy/staff")?.tabs).toHaveLength(2);
  });

  it("are none for a domain behind a flag the one answer has off, and a tab behind one leaves", () => {
    const flagged: NavDomain = { ...domain("notify", "Notifications"), requires: { flag: "notify.push" } };
    expect(shownTo([flagged], customer).map((each) => each.folder)).toEqual(["notify"]);
    expect(shownTo([flagged], { ...customer, flags: { "notify.push": false } })).toEqual([]);
    const machines = domain("machines", "Machines", ["add", "phone"]);
    const tabbed: NavDomain = { ...machines, tabs: machines.tabs.map((tab) => (tab.folder === "phone" ? { ...tab, requires: { flag: "notify.push" } } : tab)) };
    expect(shownTo([tabbed], signedOut)[0]?.tabs.map((tab) => tab.folder)).toEqual(["add"]);
    expect(opensIn([tabbed], "/machines/phone", signedOut)).toBe(false);
    expect(opensIn([tabbed], "/machines/add", signedOut)).toBe(true);
    expect(opensIn([flagged], "/notify", customer)).toBe(true);
    expect(opensIn([flagged], "/notify", signedOut)).toBe(false);
    expect(opensIn([flagged], "/account", signedOut)).toBe(true);
  });
});

describe("the profile gate", () => {
  it("sends an account that lacks what every account says to finish it, from every page but that one", () => {
    expect(gated({ needs_profile: true }, "/home")).toBe(true);
    expect(gated({ needs_profile: true }, "/welcome")).toBe(false);
    expect(gated({ needs_profile: true }, "/welcome/")).toBe(false);
    expect(gated({ needs_profile: false }, "/home")).toBe(false);
  });
});
