<!-- /cloud/settings/service: reads the service's settings through the generated client (ServiceView) and saves one group at a time; each save answers with the settings now in force. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { settingsList, settingsSave } from "../../../../../api/generated/settings.ts";
  import { content } from "../../content.ts";
  import type { ServiceSettingsState } from "../../state.ts";
  import { service as t } from "./content.ts";
  import ServiceView from "./ServiceView.svelte";
  import { pageNav } from "../../../../page-nav.ts";

  let view = $state<ServiceSettingsState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", answer: await call(settingsList, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function save(group: string, values: Record<string, string>) {
    if (view.kind !== "shown" || view.saving) return;
    const answer = view.answer;
    view = { kind: "shown", answer, saving: group };
    try {
      const saved = await call(settingsSave, { group, values });
      view = { kind: "shown", answer: saved.settings, saved: { group, changed: saved.changed } };
    } catch (error) {
      view = { kind: "shown", answer, error: { group, error: asApiError(error) } };
    }
  }

  onMount(load);
</script>

<svelte:head>
  <title>{t.title} · {content.title}</title>
</svelte:head>

<ServiceView {view} nav={nav()} onsave={save} onretry={load} />
