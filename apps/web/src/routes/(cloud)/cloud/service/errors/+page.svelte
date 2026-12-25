<!-- /cloud/service/errors: reads the errors for the range chosen, or one request id's (observe_errors_get, `?request=` in the address), and draws them (ErrorsView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { observeErrorsGet } from "../../../../../api/generated/observe.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "./content.ts";
  import ErrorsView from "./ErrorsView.svelte";
  import type { ErrorsState } from "./state.ts";

  let view = $state<ErrorsState>({ kind: "loading" });
  let hours = $state(24);
  let request = $state<string | undefined>();
  const nav = pageNav();

  const asApiError = (failure: unknown) => (failure instanceof ApiError ? failure : new ApiError("ui_error", String(failure), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", answer: await call(observeErrorsGet, { hours, request: request ?? null }) };
    } catch (failure) {
      view = { kind: "refused", error: asApiError(failure) };
    }
  }

  /** The search kept in the address, so a link finds it again. */
  function remember() {
    const url = new URL(window.location.href);
    if (request) url.searchParams.set("request", request);
    else url.searchParams.delete("request");
    history.replaceState(history.state, "", url);
  }

  onMount(() => {
    request = new URL(window.location.href).searchParams.get("request") ?? undefined;
    void load();
  });
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<ErrorsView
  {view}
  {hours}
  {request}
  nav={nav()}
  onrange={(range) => {
    hours = range;
    request = undefined;
    remember();
    void load();
  }}
  onsearch={(id) => {
    request = id;
    remember();
    void load();
  }}
/>
