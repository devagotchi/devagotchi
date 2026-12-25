<!-- /cloud/site/search: reads what search engines see of the site through the generated client (SearchView) and saves the verification codes, both at once; the engine answers with what its audit chain recorded and everything as it now stands. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { siteSearchGet, siteVerificationSet, type SiteVerificationSet } from "../../../../../api/generated/site.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content as cloud } from "../../content.ts";
  import { content as t } from "./content.ts";
  import SearchView from "./SearchView.svelte";
  import type { SearchState } from "./state.ts";

  let view = $state<SearchState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", answer: await call(siteSearchGet, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function save(codes: SiteVerificationSet) {
    if (view.kind !== "shown" || view.saving) return;
    const answer = view.answer;
    view = { kind: "shown", answer, saving: true };
    try {
      const changed = await call(siteVerificationSet, codes);
      view = { kind: "shown", answer: changed.answer, saved: changed.recorded };
    } catch (error) {
      view = { kind: "shown", answer, error: asApiError(error) };
    }
  }

  onMount(() => void load());
</script>

<svelte:head>
  <title>{t.title} · {cloud.title}</title>
</svelte:head>

<SearchView {view} nav={nav()} onsave={(codes) => void save(codes)} onretry={load} />
