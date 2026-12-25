<!-- /cloud/overview/setup: the steps that get the service ready, as the engine reads them (tenancy_service_get's `setup`: each step's state, the DNS provider read for the domain's, payments where the edition takes them; SetupView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { tenancyServiceGet } from "../../../../../api/generated/tenancy.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "../../content.ts";
  import type { SetupState } from "../../state.ts";
  import SetupView from "./SetupView.svelte";

  let view = $state<SetupState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", service: await call(tenancyServiceGet, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  function next(path: string) {
    window.location.assign(path);
  }

  onMount(() => void load());
</script>

<svelte:head>
  <title>{content.setup.title} · {content.title}</title>
</svelte:head>

<SetupView {view} nav={nav()} onnext={next} onretry={load} />
