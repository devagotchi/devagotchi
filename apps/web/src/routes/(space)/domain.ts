// What each domain folder under (space)/ says about itself in its meta.ts (ui.md U3): the
// navigation and its tabs are built from these files, never wired by hand. What a domain or a tab
// needs to be shown (a permission, a flag) is declared here too (`Requires`, ADR 0027 point 2),
// and the shell shows it only when the one answer allows it; the engine refuses the rest either way.

import type { Requires } from "../access.svelte.ts";

export interface DomainMeta extends Requires {
  /** The domain's name in the navigation. */
  label: string;
  /** Its place in the navigation, lowest first. */
  order: number;
  /** A generic icon name for it. */
  icon: string;
  /** Its tabs, each a route folder under it, by folder name, each with what it needs beyond its domain's. */
  tabs: Record<string, { label: string; order: number } & Requires>;
}
