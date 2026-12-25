<!-- /cloud/insights/overview: reads the service's numbers for the range chosen (ops_insights_get) and draws them all at once (InsightsView); a new range reads again. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { opsInsightsGet } from "../../../../../api/generated/ops.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "./content.ts";
  import InsightsView from "./InsightsView.svelte";
  import type { InsightsState } from "./state.ts";

  let view = $state<InsightsState>({ kind: "loading" });
  let days = $state(30);
  const nav = pageNav();

  const asApiError = (failure: unknown) => (failure instanceof ApiError ? failure : new ApiError("ui_error", String(failure), undefined, 0));

  async function load(range: number) {
    days = range;
    try {
      view = { kind: "shown", answer: await call(opsInsightsGet, { days: range }) };
    } catch (failure) {
      view = { kind: "refused", error: asApiError(failure) };
    }
  }

  onMount(() => void load(days));
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<InsightsView {view} {days} nav={nav()} onrange={(range) => void load(range)} />
