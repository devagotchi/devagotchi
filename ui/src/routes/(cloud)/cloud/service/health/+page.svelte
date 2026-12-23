<!-- /cloud/service/health: reads the service's health for the range chosen (observe_health_get) and draws it (HealthView); a new range reads again. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { observeHealthGet } from "../../../../../api/generated/observe.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "./content.ts";
  import HealthView from "./HealthView.svelte";
  import type { HealthState } from "./state.ts";

  let view = $state<HealthState>({ kind: "loading" });
  let hours = $state(24);
  const nav = pageNav();

  const asApiError = (failure: unknown) => (failure instanceof ApiError ? failure : new ApiError("ui_error", String(failure), undefined, 0));

  async function load(range: number) {
    hours = range;
    try {
      view = { kind: "shown", answer: await call(observeHealthGet, { hours: range }) };
    } catch (failure) {
      view = { kind: "refused", error: asApiError(failure) };
    }
  }

  onMount(() => void load(hours));
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<HealthView {view} {hours} nav={nav()} onrange={(range) => void load(range)} />
