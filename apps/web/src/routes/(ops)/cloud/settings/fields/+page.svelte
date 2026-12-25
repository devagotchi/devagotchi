<!-- /cloud/settings/fields: reads the sign-up fields through the generated client (FieldsView) and keeps the cells a person changed, all at once; the engine answers with the table as it now stands and its latest changes. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { identityFieldsGet, identityFieldsSet, type FieldChange } from "../../../../../api/generated/identity.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content as cloud } from "../../content.ts";
  import { content as t } from "./content.ts";
  import FieldsView from "./FieldsView.svelte";
  import type { FieldsState } from "./state.ts";

  let view = $state<FieldsState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", answer: await call(identityFieldsGet, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function save(changes: FieldChange[]) {
    if (view.kind !== "shown" || view.saving) return;
    const answer = view.answer;
    view = { kind: "shown", answer, saving: true };
    try {
      view = { kind: "shown", answer: await call(identityFieldsSet, { changes }), saved: changes.length };
    } catch (error) {
      view = { kind: "shown", answer, error: asApiError(error) };
    }
  }

  onMount(load);
</script>

<svelte:head>
  <title>{t.title} · {cloud.title}</title>
</svelte:head>

<FieldsView {view} nav={nav()} onsave={(changes) => void save(changes)} onretry={load} />
