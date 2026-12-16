// The app shell's navigation (ui.md U3): built from each domain folder's meta.ts, never wired by
// hand, and the words around it (U8). A domain for the hub's staff is shown only to them, as the
// engine says (`identity_session_get`); the engine refuses everyone else either way.

import type { SessionAnswer } from "../../api/generated/identity.ts";
import type { UserMenuItem } from "#coldlight/patterns/UserMenu/UserMenu.variants.ts";
import type { DomainMeta } from "./domain.ts";

export const nav = {
  label: "Hub",
  you: "You",
  yourMenu: "Your menu",
  close: "Close",
  account: "Your account",
  settings: "Hub settings",
  cloudAdmin: { label: "Cloud Admin", detail: "Run the service: customers, plans, settings" },
  signIn: "Sign in",
  signOut: "Sign out",
  role: (session: SessionAnswer) => (session.operator ? "Operator" : session.staff ? "Staff" : "Customer"),
  tabs: (domain: string) => `${domain} views`,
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
  audience: "everyone" | "staff";
  tabs: Array<{ folder: string; label: string; href: string }>;
}

/** The domains, in their order, from the meta.ts files `import.meta.glob` found. */
export function domainsOf(metas: Record<string, { meta: DomainMeta }>): NavDomain[] {
  return Object.entries(metas)
    .map(([path, module]) => ({ folder: path.split("/")[1] ?? "", meta: module.meta }))
    .sort((a, b) => a.meta.order - b.meta.order)
    .map(({ folder, meta }) => {
      const tabs = Object.entries(meta.tabs)
        .sort(([, a], [, b]) => a.order - b.order)
        .map(([tab, each]) => ({ folder: tab, label: each.label, href: `/${folder}/${tab}` }));
      return { folder, label: meta.label, icon: meta.icon, href: tabs[0]?.href ?? `/${folder}`, audience: meta.audience ?? "everyone", tabs };
    });
}

/** What `session` may see: every domain for everyone, the staff's only to the staff. */
export const shownTo = (domains: NavDomain[], session: SessionAnswer | undefined) =>
  domains.filter((domain) => domain.audience === "everyone" || session?.staff === true);
