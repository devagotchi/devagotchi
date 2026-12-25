<!-- /cloud/site/pages: reads the site's pages through the generated client (PagesView), and sends each change one at a time (a page's words saved, or the site's own words again); each answers with what the audit chain recorded and every page as it now stands. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { sitePageRestore, sitePageSave, sitePagesList, type SitePage, type SitePageChanged } from "../../../../../api/generated/site.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content as cloud } from "../../content.ts";
  import { content as t } from "./content.ts";
  import PagesView from "./PagesView.svelte";
  import { sentOf, type Change, type Draft, type PagesState } from "./state.ts";

  let view = $state<PagesState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", answer: await call(sitePagesList, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  function open(page: SitePage) {
    if (view.kind === "shown") view = { kind: "shown", answer: view.answer, open: page };
  }

  function close() {
    if (view.kind === "shown") view = { kind: "shown", answer: view.answer };
  }

  /** Sends one change; the page stays open with what it now says. */
  async function change(what: Change, page: SitePage, run: () => Promise<SitePageChanged>) {
    if (view.kind !== "shown" || view.busy) return;
    const shown = view;
    view = { ...shown, busy: what, done: undefined, error: undefined };
    try {
      const changed = await run();
      view = { kind: "shown", answer: changed.answer, open: page, done: { change: what, recorded: changed.recorded } };
    } catch (error) {
      view = { ...shown, busy: undefined, error: { change: what, error: asApiError(error) } };
    }
  }

  const save = (page: SitePage, draft: Draft) => change("save", page, () => call(sitePageSave, sentOf(page, draft)));
  const restore = (page: SitePage) => change("restore", page, () => call(sitePageRestore, { page }));

  onMount(() => void load());
</script>

<svelte:head>
  <title>{t.title} · {cloud.title}</title>
</svelte:head>

<PagesView {view} nav={nav()} onopen={open} onclose={close} onsave={save} onrestore={restore} onretry={load} />
