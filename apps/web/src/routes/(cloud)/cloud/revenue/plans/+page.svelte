<!-- /cloud/revenue/plans: reads the plans in force through the generated client and saves the operator's list (PlansView); a save answers with the plans as they now stand. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { tenancyPlansGet, tenancyPlansSet, type PlanRow } from "../../../../../api/generated/tenancy.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "../../content.ts";
  import type { PlansState } from "../../state.ts";
  import PlansView from "./PlansView.svelte";

  let view = $state<PlansState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", plans: await call(tenancyPlansGet, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function save(plans: PlanRow[]) {
    if (view.kind !== "shown" || view.busy) return;
    const shown = view.plans;
    view = { kind: "shown", plans: shown, busy: true };
    try {
      view = { kind: "shown", plans: await call(tenancyPlansSet, { plans }), done: true };
    } catch (error) {
      view = { kind: "shown", plans: shown, error: asApiError(error) };
    }
  }

  onMount(load);
</script>

<svelte:head>
  <title>{content.plans.title} · {content.title}</title>
</svelte:head>

<PlansView {view} nav={nav()} onsave={save} onretry={load} />
