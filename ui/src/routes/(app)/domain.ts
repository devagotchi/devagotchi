// What each domain folder under (app)/ says about itself in its meta.ts (ui.md U3): the
// navigation and its tabs are built from these files, never wired by hand.

export interface DomainMeta {
  /** The domain's name in the navigation. */
  label: string;
  /** Its place in the navigation, lowest first. */
  order: number;
  /** A generic icon name for it. */
  icon: string;
  /** Its tabs, each a route folder under it, by folder name. */
  tabs: Record<string, { label: string; order: number }>;
  /** Who it is shown to: everyone signed in (the default), or the hub's staff alone, as the
   * engine says (`identity_session_get`). The engine refuses the rest either way. */
  audience?: "everyone" | "staff";
}
