<!-- /cloud/service/diagnostics: reads the diagnostic levels (observe_levels_get) and changes them: level 1 through its flag (flags_set), level 2 for an account (observe_advanced_set), level 3 (observe_debug_set); each change reads the levels again (DiagnosticsView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { flagsSet } from "../../../../../api/generated/flags.ts";
  import { observeAdvancedSet, observeDebugSet, observeLevelsGet } from "../../../../../api/generated/observe.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "./content.ts";
  import DiagnosticsView from "./DiagnosticsView.svelte";
  import type { DiagnosticsState } from "./state.ts";

  let view = $state<DiagnosticsState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (failure: unknown) => (failure instanceof ApiError ? failure : new ApiError("ui_error", String(failure), undefined, 0));

  async function load() {
    try {
      view = { kind: "shown", levels: await call(observeLevelsGet, undefined) };
    } catch (failure) {
      view = { kind: "refused", error: asApiError(failure) };
    }
  }

  /** Make one change, then show the levels it left and what was recorded. */
  async function change(made: () => Promise<string>) {
    if (view.kind !== "shown") return;
    view = { ...view, changing: true, outcome: undefined };
    try {
      const recorded = await made();
      const levels = await call(observeLevelsGet, undefined);
      view = { kind: "shown", levels, outcome: { kind: "done", recorded } };
    } catch (failure) {
      if (view.kind === "shown") view = { ...view, changing: false, outcome: { kind: "refused", error: asApiError(failure) } };
    }
  }

  function service(on: boolean) {
    if (view.kind !== "shown") return;
    const key = view.levels.service.flag;
    void change(async () => (await call(flagsSet, { key, rules: [{ when: [], value: on }] })).recorded);
  }

  function advance(account: string, on: boolean, hours?: number) {
    void change(async () => (await call(observeAdvancedSet, { account, on, hours: hours ?? null })).recorded);
  }

  function debug(on: boolean, minutes?: number) {
    void change(async () => (await call(observeDebugSet, { on, minutes: minutes ?? null })).recorded);
  }

  onMount(() => void load());
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<DiagnosticsView {view} nav={nav()} onservice={service} onadvance={advance} ondebug={debug} />
