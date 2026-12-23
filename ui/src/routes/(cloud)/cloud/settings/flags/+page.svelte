<!-- /cloud/settings/flags: reads every flag through the generated client (FlagsView) and keeps one flag's rules at a time; each change answers with the flag as it is now, and the list is read again for its changes. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { flagsList, flagsSet, type Rule } from "../../../../../api/generated/flags.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content as cloud } from "../../content.ts";
  import { content as t } from "./content.ts";
  import FlagsView from "./FlagsView.svelte";
  import type { FlagsState } from "./state.ts";

  let view = $state<FlagsState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", answer: await call(flagsList, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function set(key: string, rules: Rule[]) {
    if (view.kind !== "shown" || view.busy) return;
    const answer = view.answer;
    view = { kind: "shown", answer, busy: key };
    try {
      await call(flagsSet, { key, rules });
      // Read the list again: the flag as it is now, and the change on the chain with who made it.
      view = { kind: "shown", answer: await call(flagsList, undefined), saved: key };
    } catch (error) {
      view = { kind: "shown", answer, error: { key, error: asApiError(error) } };
    }
  }

  onMount(load);
</script>

<svelte:head>
  <title>{t.title} · {cloud.title}</title>
</svelte:head>

<FlagsView {view} nav={nav()} onset={(key, rules) => void set(key, rules)} onretry={load} />
