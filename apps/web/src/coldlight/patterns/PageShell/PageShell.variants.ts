import type { ComponentMeta } from "../../catalog/types.ts";
import type { Tab } from "../../primitives/Tabs/Tabs.variants.ts";

/** The section a page is in and its pages, decided by the caller: who may open which page is the
 *  app's to say, and only the pages a person may open are given. */
export interface PageNav {
  /** The section's name, shown over the page's name. */
  section?: string;
  /** The accessible name of the row of pages (Settings pages). */
  label: string;
  /** The section's pages, each at its own address, the page shown marked `current`. */
  tabs: Tab[];
}

export const meta = {
  name: "PageShell",
  level: "pattern",
  summary:
    "Every page the same shape: its name, one plain line of what it is for, its status or key figure and its one main action at the top; its section's pages as tabs under them; how it works folded away; then the page.",
  use: "Every page of an app, so a person always finds the same things in the same places: what this is, how it stands, what to do, where else in this section to go. The page's explanation goes in `help`, closed, so the page shows only what a person needs to act.",
  avoid: "A dialog or a panel inside a page: use Card. The app's own menu of sections: that is the app's side menu, beside every page.",
  variants: {
    width: {
      description: "How wide the page runs.",
      default: "full",
      values: {
        full: "The whole width beside the menu: lists, tables and charts.",
        reading: "A comfortable line length: forms and settings.",
      },
    },
  },
  props: [
    { name: "title", type: "string", required: true, description: "The page's name, its one heading of level 1 (Domain)." },
    { name: "summary", type: "string", description: "One plain line of what the page is for (Where each of your addresses points)." },
    { name: "nav", type: "{ section?: string; label: string; tabs: Tab[] }", description: "The section it is in and that section's pages as link tabs, the page shown marked current. The row shows when there are two pages or more." },
    { name: "status", type: "Snippet", description: "How it stands, beside the name: a Badge or a key figure (All 7 right)." },
    { name: "action", type: "Snippet", description: "The page's one main action, beside the name (Check again)." },
    { name: "helpLabel", type: "string", description: "The words of the closed line that opens `help` (How this works)." },
    { name: "help", type: "Snippet", description: "How the page works and why, folded away under `helpLabel` (ui.md U14)." },
    { name: "width", type: "'full' | 'reading'", description: "See the width variants." },
    { name: "children", type: "Snippet", required: true, description: "The page itself." },
  ],
  a11y: "The title is the page's only h1, grouped with the section's name and the summary in an hgroup, so a screen reader announces the page by its name. The tabs are a labelled navigation of links (Tabs, links), the page shown marked aria-current=\"page\"; the help is a native details element. Nothing is hidden from a keyboard; the header wraps instead of scrolling sideways on a phone.",
  example:
    '<PageShell title={t.title} summary={t.summary} nav={nav} helpLabel={t.how}>{#snippet status()}<Badge tone="success">{t.allRight}</Badge>{/snippet}{#snippet action()}<Button onclick={check}>{t.check}</Button>{/snippet}{#snippet help()}<p>{t.explained}</p>{/snippet}…</PageShell>',
} as const satisfies ComponentMeta;

export type PageShellWidth = keyof typeof meta.variants.width.values;
