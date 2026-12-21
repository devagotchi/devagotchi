import { describe, expect, it } from "vitest";
import type { SessionAnswer } from "../../api/generated/identity.ts";
import { barOf, BAR, currentOf, find, nav, neighbourOf, placesOf, type NavDomain } from "./shell.ts";

const domain = (folder: string, label: string, tabs: string[] = []): NavDomain => ({
  folder,
  label,
  icon: "dot",
  href: tabs[0] ? `/${folder}/${tabs[0]}` : `/${folder}`,
  audience: "everyone",
  tabs: tabs.map((tab) => ({ folder: tab, label: tab[0]!.toUpperCase() + tab.slice(1), href: `/${folder}/${tab}` })),
});

const shown = [
  domain("home", "Home"),
  domain("asks", "Asks"),
  domain("agenticff", "Projects"),
  domain("machines", "Machines", ["add"]),
  domain("connections", "Connections"),
  domain("ops", "Ops", ["tokens", "calls"]),
];

const customer: SessionAnswer = { signed_in: true, name: "Sam", staff: false, operator: false, settings: false, permissions: [] };
const signedOut: SessionAnswer = { signed_in: false, name: null, staff: false, operator: false, settings: false, permissions: [] };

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
