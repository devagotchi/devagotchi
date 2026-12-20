// What each section folder under (cloud)/cloud/ says about itself in its meta.ts: Cloud Admin's left
// menu is built from these files, never wired by hand, so the folders are the taxonomy (a section,
// then its pages, each a route folder under it). A page the engine serves (the hub settings) names
// its address instead of a folder. Each page names the permission it needs (`access`); the menu
// shows a person only the pages their session's permissions open, and the engine checks each
// permission again on every call (engine/hub/src/authz).

import type { SessionAnswer } from "../../api/generated/identity.ts";

/** A permission the engine checks, as `domain:action` (engine/hub/src/authz/model.rs). */
export type Permission =
  | "service:read"
  | "service:manage"
  | "customers:read"
  | "customers:manage"
  | "plans:manage"
  | "billing:read"
  | "billing:manage"
  | "providers:read"
  | "providers:manage"
  | "staff:read"
  | "staff:manage"
  | "roles:manage"
  | "insights:read"
  | "audit:read"
  | "support:access"
  | "settings:manage";

/** Every permission, as an operator holds them (the owner, or an account holding Admin). */
export const everyPermission: Permission[] = [
  "service:read",
  "service:manage",
  "customers:read",
  "customers:manage",
  "plans:manage",
  "billing:read",
  "billing:manage",
  "providers:read",
  "providers:manage",
  "staff:read",
  "staff:manage",
  "roles:manage",
  "insights:read",
  "audit:read",
  "support:access",
  "settings:manage",
];

export interface SectionMeta {
  /** The section's name in the menu. */
  label: string;
  /** Its place in the menu, lowest first. */
  order: number;
  /** A generic icon name for it. */
  icon: string;
  /** What its pages need, unless a page names its own. */
  access: Permission;
  /** Its pages, each a route folder under it by folder name, or a page of the engine's (`href`). */
  pages: Record<string, { label: string; order: number; href?: string; access?: Permission }>;
}

/** One section in the menu: its label, its first page, and its pages. */
export interface CloudSection {
  folder: string;
  label: string;
  icon: string;
  href: string;
  /** `external`: a page the engine serves, loaded in full rather than by the app's router. */
  pages: Array<{ folder: string; label: string; href: string; external: boolean; access: Permission }>;
}

/** Cloud Admin's own address. */
export const CLOUD_ROOT = "/cloud";

/** The sections, in their order, from the meta.ts files `import.meta.glob` found. */
export function sectionsOf(metas: Record<string, { meta: SectionMeta }>): CloudSection[] {
  return Object.entries(metas)
    .map(([path, module]) => ({ folder: path.split("/").at(-2) ?? "", meta: module.meta }))
    .sort((a, b) => a.meta.order - b.meta.order)
    .map(({ folder, meta }) => {
      const pages = Object.entries(meta.pages)
        .sort(([, a], [, b]) => a.order - b.order)
        .map(([page, each]) => ({ folder: page, label: each.label, href: each.href ?? `${CLOUD_ROOT}/${folder}/${page}`, external: each.href !== undefined, access: each.access ?? meta.access }));
      return { folder, label: meta.label, icon: meta.icon, href: pages[0]?.href ?? `${CLOUD_ROOT}/${folder}`, pages };
    });
}

/** The section `path` is in, if any. */
export const sectionAt = (sections: CloudSection[], path: string) =>
  sections.find((section) => path === `${CLOUD_ROOT}/${section.folder}` || path.startsWith(`${CLOUD_ROOT}/${section.folder}/`));

/** What a session holds, as the menu reads it. */
type Holds = Pick<SessionAnswer, "staff" | "permissions">;

/** The sections and pages `session`'s permissions open, each section going to its first such page;
 * none for anyone not on the hub's staff. */
export function sectionsFor(sections: CloudSection[], session?: Holds): CloudSection[] {
  if (!session?.staff) return [];
  return sections.flatMap((section) => {
    const pages = section.pages.filter((page) => session.permissions.includes(page.access));
    const first = pages[0];
    return first ? [{ ...section, href: first.href, pages }] : [];
  });
}

/** Whether `session` may open the page at `path`: a path that is no section's page is the engine's
 * to answer. */
export function opens(sections: CloudSection[], path: string, session?: Holds): boolean {
  const page = sections.flatMap((section) => section.pages).find((entry) => entry.href === path);
  return page === undefined || (session?.permissions.includes(page.access) ?? false);
}
