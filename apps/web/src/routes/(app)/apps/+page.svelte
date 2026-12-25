<!-- /apps: reads the person's connected AI apps through the generated client, sets an app's switches and ends its session on request (AppsView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../api/call.ts";
  import {
    identityAppEnd,
    identityAppScopesSet,
    identityAppsList,
    type AppChanged,
    type Scope,
  } from "../../../api/generated/identity.ts";
  import AppsView, { type AppsState } from "./AppsView.svelte";
  import { content } from "./content.ts";

  let view = $state<AppsState>({ kind: "loading" });

  const asApiError = (error: unknown) =>
    error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0);

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", apps: await call(identityAppsList, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function change(id: string, send: () => Promise<AppChanged>) {
    if (view.kind !== "shown" || view.saving) return;
    const apps = view.apps;
    view = { kind: "shown", apps, saving: id };
    try {
      const changed = await send();
      view = { kind: "shown", apps: changed.apps, recorded: changed.recorded };
    } catch (error) {
      view = { kind: "shown", apps, error: asApiError(error) };
    }
  }

  const switched = (id: string, scopes: Scope[]) => change(id, () => call(identityAppScopesSet, { id, scopes }));
  const ended = (id: string) => change(id, () => call(identityAppEnd, { id }));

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

<AppsView {view} onswitch={switched} onend={ended} onretry={load} onnext={next} />
