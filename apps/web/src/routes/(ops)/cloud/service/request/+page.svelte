<!-- /cloud/service/request: reads one request's trace (observe_request_get, `?id=` in the address) and draws it (RequestView); another id reads that one. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { observeRequestGet } from "../../../../../api/generated/observe.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "./content.ts";
  import RequestView from "./RequestView.svelte";
  import type { RequestState } from "./state.ts";

  let view = $state<RequestState>({ kind: "asking" });
  const nav = pageNav();

  const asApiError = (failure: unknown) => (failure instanceof ApiError ? failure : new ApiError("ui_error", String(failure), undefined, 0));

  async function open(id: string) {
    const url = new URL(window.location.href);
    url.searchParams.set("id", id);
    history.replaceState(history.state, "", url);
    view = { kind: "loading", id };
    try {
      view = { kind: "shown", answer: await call(observeRequestGet, { id }) };
    } catch (failure) {
      view = { kind: "refused", id, error: asApiError(failure) };
    }
  }

  onMount(() => {
    const id = new URL(window.location.href).searchParams.get("id");
    if (id) void open(id);
  });
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<RequestView {view} nav={nav()} onopen={(id) => void open(id)} />
