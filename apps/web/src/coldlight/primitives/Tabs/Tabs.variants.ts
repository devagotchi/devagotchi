import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Tabs",
  level: "primitive",
  summary: "A row of tabs: one of several panels of the same thing at a time, or the pages of one section, each at its own address.",
  use: "Panels: views of one object that a person moves between freely on one page (a machine's overview, sessions and logs). Links: the pages of one section, each its own address, so a tab can be linked to, kept in the history and opened in a new tab (a settings section's Service, Providers and Domain).",
  avoid: "Steps that must happen in order: use a form with sections. A section's own list of places beside the page: use the app's side menu. Choosing a value for a form: use Select.",
  variants: {
    kind: {
      description: "What a tab does when chosen.",
      default: "panels",
      values: {
        panels: "Shows its panel on this page (the WAI-ARIA tabs pattern): give `panel`.",
        links: "Goes to its page (a navigation of links): give each tab its `href`, and mark the page shown with `current`.",
      },
    },
  },
  props: [
    { name: "label", type: "string", required: true, description: "The accessible name of the row of tabs (Machine views; Settings pages)." },
    {
      name: "tabs",
      type: "Array<{ id: string; label: string; disabled?: boolean; href?: string; current?: boolean; external?: boolean }>",
      required: true,
      description: "The tabs, in order. A disabled panel tab is shown but cannot be chosen. A link tab has its `href`; `current` marks the page shown; `external` is a page the app's router does not serve, loaded in full.",
    },
    { name: "kind", type: "'panels' | 'links'", description: "See the kind variants. Panels unless given." },
    { name: "selected", type: "string", description: "Panels: the id of the chosen tab. Bindable. Without one, the first tab that is not disabled is chosen." },
    { name: "panel", type: "Snippet<[string]>", description: "Panels: renders the panel of the chosen tab, given its id. Required for panels." },
  ],
  a11y: "Panels: the WAI-ARIA tabs pattern with automatic activation: one tab is in the Tab order (roving tabindex); ArrowLeft and ArrowRight move to the previous and next tab and choose it, Home and End the first and last; disabled tabs are skipped. The chosen tab has aria-selected and aria-controls its panel; the panel is labelled by its tab. Links: a labelled navigation landmark of ordinary links, each in the Tab order and followed with Enter, the page shown marked aria-current=\"page\" (never role=tab, which promises a panel on this page); the browser's back and forward move between them. Each tab is at least 48 dp tall with a visible focus ring. The row scrolls sideways inside itself on a narrow screen, and the current link is scrolled into view.",
  example: '<Tabs label={t.machineViews} {tabs} bind:selected>{#snippet panel(id)}<MachineView {id} />{/snippet}</Tabs>\n<Tabs kind="links" label={t.settingsPages} tabs={[{ id: "dns", label: "Domain", href: "/cloud/settings/dns", current: true }]} />',
} as const satisfies ComponentMeta;

export type TabsKind = keyof typeof meta.variants.kind.values;

export interface Tab {
  id: string;
  label: string;
  disabled?: boolean;
  /** Links: where the tab goes. */
  href?: string;
  /** Links: the page shown now. */
  current?: boolean;
  /** Links: a page the app's router does not serve, loaded in full. */
  external?: boolean;
}
