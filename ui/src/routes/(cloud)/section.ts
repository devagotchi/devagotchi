// What each section folder under (cloud)/cloud/ says about itself in its meta.ts: Cloud Admin's left
// menu is built from these files, never wired by hand, so the folders are the taxonomy (a section,
// then its pages, each a route folder under it). A page the engine serves (the hub settings) names
// its address instead of a folder.

export interface SectionMeta {
  /** The section's name in the menu. */
  label: string;
  /** Its place in the menu, lowest first. */
  order: number;
  /** A generic icon name for it. */
  icon: string;
  /** Its pages, each a route folder under it by folder name, or a page of the engine's (`href`). */
  pages: Record<string, { label: string; order: number; href?: string }>;
}

/** One section in the menu: its label, its first page, and its pages. */
export interface CloudSection {
  folder: string;
  label: string;
  icon: string;
  href: string;
  /** `external`: a page the engine serves, loaded in full rather than by the app's router. */
  pages: Array<{ folder: string; label: string; href: string; external: boolean }>;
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
        .map(([page, each]) => ({ folder: page, label: each.label, href: each.href ?? `${CLOUD_ROOT}/${folder}/${page}`, external: each.href !== undefined }));
      return { folder, label: meta.label, icon: meta.icon, href: pages[0]?.href ?? `${CLOUD_ROOT}/${folder}`, pages };
    });
}

/** The section `path` is in, if any. */
export const sectionAt = (sections: CloudSection[], path: string) =>
  sections.find((section) => path === `${CLOUD_ROOT}/${section.folder}` || path.startsWith(`${CLOUD_ROOT}/${section.folder}/`));
