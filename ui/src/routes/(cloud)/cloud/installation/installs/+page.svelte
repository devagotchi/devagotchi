<!-- /cloud/installation/installs: reads the installs for the range chosen (ops_installs_get) and draws them (InstallsView); a new range reads again. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { opsInstallsGet } from "../../../../../api/generated/ops.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "./content.ts";
  import InstallsView from "./InstallsView.svelte";
  import type { InstallsState } from "./state.ts";

  let view = $state<InstallsState>({ kind: "loading" });
  let days = $state(30);
  const nav = pageNav();

  const asApiError = (failure: unknown) => (failure instanceof ApiError ? failure : new ApiError("ui_error", String(failure), undefined, 0));

  async function load(range: number) {
    days = range;
    try {
      view = { kind: "shown", answer: await call(opsInstallsGet, { days: range }) };
    } catch (failure) {
      view = { kind: "refused", error: asApiError(failure) };
    }
  }

  onMount(() => void load(days));
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<InstallsView {view} {days} nav={nav()} onrange={(range) => void load(range)} />
