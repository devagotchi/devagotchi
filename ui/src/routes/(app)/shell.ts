// The app shell's navigation (ui.md U3): built from each domain folder's meta.ts, never wired by
// hand, and the words around it (U8). A domain or a tab is shown only when the one answer
// (`identity_session_get`, ADR 0027 point 2) allows what its meta.ts declares it needs: a
// permission held, a flag on; the engine refuses everyone else either way.
// On a computer the domains are a side menu; on a phone (`PHONE`) the first four are a tab bar at
// the foot of the screen, and the rest, with every tab and the person's own places, are in the
// Go-to sheet that More opens (mobile-navigation.md). A domain's tabs are its pages' own (navOf,
// shown by each page's header), not the menu's.

import type { SessionAnswer } from "../../api/generated/identity.ts";
import type { UserMenuItem } from "#coldlight/patterns/UserMenu/UserMenu.variants.ts";
import type { Way } from "#coldlight/motion/gestures.ts";
import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
import { allows, type Answer, type Requires } from "../access.svelte.ts";
import type { DomainMeta } from "./domain.ts";

/** When the shell is a phone's: the same width AppNav's and the layout's CSS switch at. */
export const PHONE = "(width <= 80ch)";

/** How many domains the phone's tab bar holds before More. */
export const BAR = 4;

export const nav = {
  brand: "Devagotchi",
  label: "Hub",
  bar: "Main places",
  more: "More",
  goTo: "Go to",
  find: "Find a place",
  places: "Places",
  results: (query: string) => `Places called “${query}”`,
  none: (query: string) => `Nothing here is called “${query}”. Try another word, or clear the search to see every place.`,
  /** A count on a tab, as its badge shows it and as it is read out. */
  count: { shown: (count: number) => (count > 99 ? "99+" : String(count)), read: (label: string, count: number) => `${label}, ${count} new` },
  you: "You",
  yourMenu: "Your menu",
  close: "Close",
  account: "Your account",
  settings: "Hub settings",
  cloudAdmin: { label: "Cloud Admin", detail: "Run the service: customers, plans, settings" },
  /** Which view this is, in the person's menu: their own space, as every customer has. */
  here: "In your dashboard",
  signIn: "Sign in",
  signOut: "Sign out",
  /** A page the person's answer does not open: not theirs, or not on this hub yet. */
  closed: { title: "This page is not open here", body: "It is not on for your account on this hub. The pages in the menu are the ones that are." },
  role: (session: SessionAnswer) => (session.operator ? "Operator" : session.staff ? "Staff" : "Customer"),
  tabs: (domain: string) => `${domain} pages`,
  paths: { account: "/account", settings: "/admin", signIn: "/auth/login", signOut: "/auth/logout", cloud: "/cloud" },
};

/** Where `session`'s menu goes: Cloud Admin first for the hub's staff, then their account and, for
 * the hub's owner or an operator, its settings. The engine refuses whatever a role may not do. */
export function menuOf(session: SessionAnswer): UserMenuItem[] {
  return [
    ...(session.staff ? [{ ...nav.cloudAdmin, href: nav.paths.cloud, switch: true }] : []),
    { label: nav.account, href: nav.paths.account },
    ...(session.settings ? [{ label: nav.settings, href: nav.paths.settings }] : []),
  ];
}

/** One domain in the navigation: its label, where it goes, and its tabs. */
export interface NavDomain {
  folder: string;
  label: string;
  /** Its generic icon name, from its meta.ts. */
  icon: string;
  href: string;
  /** What it needs to be shown (its meta.ts). */
  requires: Requires;
  tabs: Array<{ folder: string; label: string; href: string; requires: Requires }>;
}

/** The domains, in their order, from the meta.ts files `import.meta.glob` found. */
export function domainsOf(metas: Record<string, { meta: DomainMeta }>): NavDomain[] {
  return Object.entries(metas)
    .map(([path, module]) => ({ folder: path.split("/")[1] ?? "", meta: module.meta }))
    .sort((a, b) => a.meta.order - b.meta.order)
    .map(({ folder, meta }) => {
      const tabs = Object.entries(meta.tabs)
        .sort(([, a], [, b]) => a.order - b.order)
        .map(([tab, each]) => ({ folder: tab, label: each.label, href: `/${folder}/${tab}`, requires: requiresOf(each) }));
      return { folder, label: meta.label, icon: meta.icon, href: tabs[0]?.href ?? `/${folder}`, requires: requiresOf(meta), tabs };
    });
}

/** What a meta.ts declares a domain or a tab needs, and nothing else of it. */
const requiresOf = (meta: Requires): Requires => ({
  ...(meta.access ? { access: meta.access } : {}),
  ...(meta.flag ? { flag: meta.flag } : {}),
  ...(meta.entitlement ? { entitlement: meta.entitlement } : {}),
});

/** What `session` may see: each domain, and each of its tabs, whose needs the one answer allows. */
export const shownTo = (domains: NavDomain[], session: Answer | undefined) =>
  domains
    .filter((domain) => allows(session, domain.requires))
    .map((domain) => ({ ...domain, tabs: domain.tabs.filter((tab) => allows(session, tab.requires)) }));

/** Whether `session` may open the page at `path`: a page of a domain or a tab it may not see is
 * not shown; a path that is no domain's is the engine's to answer. */
export function opensIn(domains: NavDomain[], path: string, session: Answer | undefined): boolean {
  const domain = currentOf(domains, path);
  if (!domain) return true;
  const tab = domain.tabs.find((each) => path === each.href || path.startsWith(`${each.href}/`));
  return allows(session, domain.requires) && (tab === undefined || allows(session, tab.requires));
}

/** The domain `path` is in. */
export const currentOf = (domains: NavDomain[], path: string) =>
  domains.find((domain) => path === `/${domain.folder}` || path.startsWith(`/${domain.folder}/`));

/** The domain `path` is in and its tabs, for the page's own header (PageShell): each tab its own
 *  address, the page shown current. Only the domains `shown` to the person give any. */
export function navOf(shown: NavDomain[], path: string): PageNav | undefined {
  const domain = currentOf(shown, path);
  if (!domain) return undefined;
  return {
    section: domain.label,
    label: nav.tabs(domain.label),
    tabs: domain.tabs.map((tab) => ({ id: tab.folder, label: tab.label, href: tab.href, current: path === tab.href })),
  };
}

/** The phone's tab bar: the first `BAR` domains the person may see, in order; the rest are under More. */
export function barOf(shown: NavDomain[]): { tabs: NavDomain[]; more: NavDomain[] } {
  return { tabs: shown.slice(0, BAR), more: shown.slice(BAR) };
}

/** Where a swipe `way` goes from `path`: the next or previous tab of the bar, when `path` is that
 *  tab's own page (a swipe on a page deeper in a domain stays there). */
export function neighbourOf(tabs: NavDomain[], path: string, way: Way): NavDomain | undefined {
  const here = tabs.findIndex((domain) => path === domain.href || path === `/${domain.folder}`);
  if (here < 0) return undefined;
  return tabs[here + (way === "next" ? 1 : -1)];
}

/** One entry of the Go-to sheet: a domain, one of its tabs, or one of the person's own places. */
export interface Place {
  /** Unique among the places. */
  key: string;
  label: string;
  /** Where it goes; for signing out, where its form posts. */
  href: string;
  kind: "domain" | "tab" | "account" | "sign-out";
  /** The domain it belongs to, for a domain and its tabs. */
  folder?: string;
  /** Its domain's generic icon name. */
  icon?: string;
  /** What it is under: its domain's name, for a tab. */
  group?: string;
  /** One line under its name (Cloud Admin's). */
  detail?: string;
  /** A move to another view: the browser loads it from the hub (UserMenuItem's `switch`). */
  switch?: boolean;
}

/** Every place of the Go-to sheet, in order: each domain `shown`, each followed by its tabs, then
 *  the person's own: their menu's items and signing out, or signing in. */
export function placesOf(shown: NavDomain[], session: SessionAnswer | undefined): Place[] {
  const domains = shown.flatMap((domain): Place[] => [
    { key: domain.folder, label: domain.label, href: domain.href, kind: "domain", folder: domain.folder, icon: domain.icon },
    ...domain.tabs.map((tab): Place => ({
      key: `${domain.folder}/${tab.folder}`,
      label: tab.label,
      href: tab.href,
      kind: "tab",
      folder: domain.folder,
      icon: domain.icon,
      group: domain.label,
    })),
  ]);
  if (!session) return domains;
  if (!session.signed_in) return [...domains, { key: "account:sign-in", label: nav.signIn, href: nav.paths.signIn, kind: "account" }];
  return [
    ...domains,
    ...menuOf(session).map((item): Place => ({ key: `account:${item.href}`, label: item.label, href: item.href, kind: "account", detail: item.detail, switch: item.switch })),
    { key: "account:sign-out", label: nav.signOut, href: nav.paths.signOut, kind: "sign-out" },
  ];
}

/** Letters as a search compares them: lower case, without accents. */
const fold = (text: string) => text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();

/** The places whose name has every word of `query` in it; a tab is found by its domain's name too. */
export function find(places: Place[], query: string): Place[] {
  const words = fold(query).split(/\s+/).filter(Boolean);
  if (words.length === 0) return places;
  return places.filter((place) => {
    const name = fold(place.group ? `${place.label} ${place.group}` : place.label);
    return words.every((word) => name.includes(word));
  });
}

/** Where an account finishes what every account says (ADR 0020's profile gate). */
export const WELCOME = "/welcome";

/** Whether `session` is sent to finish its account before the page at `path`: it lacks something
 * every account says, and it is not on the page that asks for it. */
export const gated = (session: Pick<SessionAnswer, "needs_profile">, path: string) =>
  session.needs_profile && path.replace(/\/$/, "") !== WELCOME;
