// The section a page is in and that section's pages, which the page's own header shows as tabs
// (PageShell): the layout decides them from the folders' meta.ts and what the person may open,
// and each page passes them to its view. A view stays drawable alone (its stories give its own).

import { getContext, setContext } from "svelte";
import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";

const KEY = Symbol("page-nav");

/** The layout gives its pages their section and tabs, read again whenever they change. */
export function givePageNav(read: () => PageNav | undefined): void {
  setContext(KEY, read);
}

/** A page reads its section and tabs; outside a layout that gives them, there are none. */
export function pageNav(): () => PageNav | undefined {
  return getContext<(() => PageNav | undefined) | undefined>(KEY) ?? (() => undefined);
}
