<!-- /cloud/service/modules: reads what the service is made of (modules_list) and turns a module off or on through its flag (flags_set), then reads the list again (ModulesView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { flagsSet } from "../../../../../api/generated/flags.ts";
  import { modulesList, type ModuleView } from "../../../../../api/generated/modules.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "./content.ts";
  import ModulesView from "./ModulesView.svelte";
  import { rulesFor, type ModulesState } from "./state.ts";

  let view = $state<ModulesState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (failure: unknown) => (failure instanceof ApiError ? failure : new ApiError("ui_error", String(failure), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", answer: await call(modulesList, undefined) };
    } catch (failure) {
      view = { kind: "refused", error: asApiError(failure) };
    }
  }

  async function turn(module: ModuleView, on: boolean) {
    if (view.kind !== "shown" || view.changing || module.switch === null) return;
    const answer = view.answer;
    view = { kind: "shown", answer, changing: module.key };
    try {
      await call(flagsSet, { key: module.switch, rules: rulesFor(on) });
      view = { kind: "shown", answer: await call(modulesList, undefined), outcome: { kind: "done", title: module.title, on } };
    } catch (failure) {
      view = { kind: "shown", answer, outcome: { kind: "refused", error: asApiError(failure) } };
    }
  }

  onMount(() => void load());
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<ModulesView {view} nav={nav()} onturn={(module, on) => void turn(module, on)} onretry={() => void load()} />
