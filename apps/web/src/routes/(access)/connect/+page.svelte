<!-- /connect: loads the hub's answer through the generated client and shows it (ConnectView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../api/call.ts";
  import { connectorsList } from "../../../api/generated/client-catalog.ts";
  import ConnectView, { type ConnectState } from "./ConnectView.svelte";
  import { content } from "./content.ts";

  let view = $state<ConnectState>({ kind: "loading" });

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "ready", answer: await call(connectorsList, undefined) };
    } catch (error) {
      view = {
        kind: "failed",
        error: error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0),
      };
    }
  }

  onMount(load);
</script>

<svelte:head>
  <title>{content.title}</title>
  <meta name="description" content={content.description} />
</svelte:head>

<ConnectView {view} onretry={load} />
