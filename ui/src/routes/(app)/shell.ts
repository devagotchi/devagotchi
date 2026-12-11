// The app shell's navigation (ui.md U3): built from each domain folder's meta.ts, never wired by
// hand, and the words around it (U8). A domain for the hub's staff is shown only to them, as the
// engine says (`identity_session_get`); the engine refuses everyone else either way.

import type { SessionAnswer } from "../../api/generated/identity.ts";
import type { DomainMeta } from "./domain.ts";

export const nav = {
  label: "Hub",
  signedInAs: (name: string) => `Signed in as ${name}`,
  you: "You",
  account: "Your account",
  settings: "Hub settings",
  signIn: "Sign in",
  tabs: (domain: string) => `${domain} views`,
  paths: { account: "/account", settings: "/admin", signIn: "/auth/login" },
};

/** One domain in the navigation: its label, where it goes, and its tabs. */
export interface NavDomain {
  folder: string;
  label: string;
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
      return { folder, label: meta.label, href: tabs[0]?.href ?? `/${folder}`, audience: meta.audience ?? "everyone", tabs };
    });
}

/** What `session` may see: every domain for everyone, the staff's only to the staff. */
export const shownTo = (domains: NavDomain[], session: SessionAnswer | undefined) =>
  domains.filter((domain) => domain.audience === "everyone" || session?.staff === true);
