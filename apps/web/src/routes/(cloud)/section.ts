// What each section folder under (cloud)/cloud/ says about itself in its meta.ts: Cloud Admin's left
// menu (its sections) and each page's tabs (its section's pages) are built from these files, never
// wired by hand, so the folders are the taxonomy (a section, then its pages, each a route folder
// under it). A page the engine serves (the hub settings) names its address instead of a folder.
// Each page names what it needs (`access`, a permission the engine generates; `flag`, a flag the
// one answer gives), and a test holds each declaration to what its endpoints check
// (routes/pages.test.ts); the menu and the tabs show a person only the pages the one answer
// (ADR 0027 point 2) allows, and the engine checks each permission and flag again on every call
// (apps/hub/src/identity/authz, apps/hub/src/ops/flags).

import type { FlagKey } from "../../api/generated/access.ts";
import type { Permission, SessionAnswer } from "../../api/generated/identity.ts";
import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
import { allows, type Requires } from "../access.svelte.ts";
import { cloud } from "./cloud.ts";

export interface SectionMeta {
  /** The section's name in the menu. */
  label: string;
  /** Its place in the menu, lowest first. */
  order: number;
  /** A generic icon name for it. */
  icon: string;
  /** What its pages need, unless a page names its own. */
  access: Permission;
  /** A flag every one of its pages needs on (a release flag hides unfinished work). */
  flag?: FlagKey;
  /** Its pages, each a route folder under it by folder name, or a page of the engine's (`href`). */
  pages: Record<string, { label: string; order: number; href?: string; access?: Permission; flag?: FlagKey }>;
}

/** One section in the menu: its label, its first page, and its pages. */
export interface CloudSection {
  folder: string;
  label: string;
  icon: string;
  href: string;
  /** `external`: a page the engine serves, loaded in full rather than by the app's router. */
  pages: Array<{ folder: string; label: string; href: string; external: boolean; access: Permission; requires: Requires }>;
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
        .map(([page, each]) => {
          const access = each.access ?? meta.access;
          const flag = each.flag ?? meta.flag;
          const requires: Requires = flag ? { access, flag } : { access };
          return { folder: page, label: each.label, href: each.href ?? `${CLOUD_ROOT}/${folder}/${page}`, external: each.href !== undefined, access, requires };
        });
      return { folder, label: meta.label, icon: meta.icon, href: pages[0]?.href ?? `${CLOUD_ROOT}/${folder}`, pages };
    });
}

/** The section `path` is in, if any. */
export const sectionAt = (sections: CloudSection[], path: string) =>
  sections.find((section) => path === `${CLOUD_ROOT}/${section.folder}` || path.startsWith(`${CLOUD_ROOT}/${section.folder}/`));

/** What a session holds, as the menu reads it. */
type Holds = Pick<SessionAnswer, "staff" | "permissions" | "flags">;

/** The sections and pages the one answer opens to `session` (each page's permission held, its flag
 * on), each section going to its first such page; none for anyone not on the hub's staff. */
export function sectionsFor(sections: CloudSection[], session?: Holds): CloudSection[] {
  if (!session?.staff) return [];
  return sections.flatMap((section) => {
    const pages = section.pages.filter((page) => allows(session, page.requires));
    const first = pages[0];
    return first ? [{ ...section, href: first.href, pages }] : [];
  });
}

/** The section `path` is in and its pages as the page's tabs (PageShell), from `sections` as the
 * person may see them (`sectionsFor`): a page they may not open is not a tab. */
export function navAt(sections: CloudSection[], path: string): PageNav | undefined {
  const section = sectionAt(sections, path);
  if (!section) return undefined;
  return {
    section: section.label,
    label: cloud.pagesOf(section.label),
    tabs: section.pages.map((page) => ({ id: page.folder, label: page.label, href: page.href, current: page.href === path, external: page.external })),
  };
}

/** Whether `session` may open the page at `path`: a path that is no section's page is the engine's
 * to answer. */
export function opens(sections: CloudSection[], path: string, session?: Holds): boolean {
  const page = sections.flatMap((section) => section.pages).find((entry) => entry.href === path);
  return page === undefined || allows(session, page.requires);
}
