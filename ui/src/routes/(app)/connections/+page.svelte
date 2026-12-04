<!-- /connections: reads the person's connections through the generated client, connects a service (the hub checks its key first) and removes one on request (ConnectionsView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../api/call.ts";
  import {
    connectionsAdd,
    connectionsList,
    connectionsRemove,
    type ConnectionAdd,
    type ConnectionsChanged,
  } from "../../../api/generated/connections.ts";
  import ConnectionsView, { type ConnectionsState } from "./ConnectionsView.svelte";
  import { content } from "./content.ts";

  let view = $state<ConnectionsState>({ kind: "loading" });

  const asApiError = (error: unknown) =>
    error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0);

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", list: await call(connectionsList, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function change(busy: { adding?: boolean; removing?: string }, send: () => Promise<ConnectionsChanged>) {
    if (view.kind !== "shown" || view.adding || view.removing) return;
    const list = view.list;
    view = { kind: "shown", list, ...busy };
    try {
      const changed = await send();
      view = { kind: "shown", list: changed.list, recorded: changed.recorded };
    } catch (error) {
      view = { kind: "shown", list, error: asApiError(error) };
    }
  }

  const added = (input: ConnectionAdd) => change({ adding: true }, () => call(connectionsAdd, input));
  const removed = (name: string) => change({ removing: name }, () => call(connectionsRemove, { name }));

  // A refusal's `next` is a page of the hub's own (its sign-in), not one of this app's routes:
  // the browser goes there itself.
  function next(path: string) {
    window.location.assign(path);
  }

  onMount(load);
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<ConnectionsView {view} onadd={added} onremove={removed} onretry={load} onnext={next} />
