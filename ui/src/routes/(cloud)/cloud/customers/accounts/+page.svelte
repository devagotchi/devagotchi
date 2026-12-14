<!-- /cloud/customers/accounts: reads the operator console through the generated client, lets a waiting customer in and changes a customer's plan (CustomersView); each change answers with the console as it now stands. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { tenancyAdmit, tenancyConsoleGet, tenancyPlanSet, tenancySignUpSet, type ConsoleAnswer, type PlanSet } from "../../../../../api/generated/tenancy.ts";
  import { content } from "../../content.ts";
  import type { ConsoleState } from "../../state.ts";
  import CustomersView from "./CustomersView.svelte";

  let view = $state<ConsoleState>({ kind: "loading" });

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", console: await call(tenancyConsoleGet, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function change(busy: string, send: () => Promise<ConsoleAnswer>) {
    if (view.kind !== "shown" || view.busy) return;
    const console = view.console;
    view = { kind: "shown", console, busy };
    try {
      view = { kind: "shown", console: await send() };
    } catch (error) {
      view = { kind: "shown", console, error: asApiError(error) };
    }
  }

  const admitted = (tenant: string, plan?: string) => change(tenant, () => call(tenancyAdmit, { tenants: [tenant], plan: plan ?? null }));
  const planned = (set: PlanSet) => change(set.tenant, () => call(tenancyPlanSet, set));
  const signedUp = (mode: string) => change("sign-up", () => call(tenancySignUpSet, { mode }));

  // A refusal's `next` may be a page of the hub's own (its account page): the browser goes there.
  function next(path: string) {
    window.location.assign(path);
  }

  onMount(load);
</script>

<svelte:head>
  <title>{content.customers.title} · {content.title}</title>
</svelte:head>

<CustomersView {view} onadmit={admitted} onplan={planned} onsignup={signedUp} onretry={load} onnext={next} />
