// Cloud Admin's sections, read once from the section folders' meta.ts (cloud/<section>/meta.ts):
// the shell, its first page and the tests all use this list, so the taxonomy is the folders.
import { sectionsOf, type SectionMeta } from "./section.ts";

export const sections = sectionsOf(import.meta.glob<{ meta: SectionMeta }>("./cloud/*/meta.ts", { eager: true }));
