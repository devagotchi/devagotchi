<!-- /cloud/customers/customer: reads the customer `?tenant=` names through the generated client (tenancy_customer_get), with what their space used over 30 days when the viewer may read usage (tenancy_usage_get), and makes the page's changes: their plan (tenancy_plan_set, then the page read again), their space suspended or resumed (tenancy_suspend, tenancy_resume), their welcome sent again (tenancy_welcome_send), the staff's notes (tenancy_note_add, tenancy_note_delete). Each change answers with what now stands (CustomerView). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import {
    tenancyCustomerGet,
    tenancyNoteAdd,
    tenancyNoteDelete,
    tenancyPlanSet,
    tenancyResume,
    tenancySuspend,
    tenancyUsageGet,
    tenancyWelcomeSend,
    type CustomerAnswer,
    type PlanSet,
  } from "../../../../../api/generated/tenancy.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content as shared } from "../../content.ts";
  import { permitted } from "../../state.ts";
  import { content } from "./content.ts";
  import CustomerView from "./CustomerView.svelte";
  import { nameOf, tenantFrom, type Busy, type CustomerState } from "./state.ts";

  /** The days of use the page shows. */
  const DAYS = 30;

  let view = $state<CustomerState>({ kind: "asking" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load(tenant: string) {
    view = { kind: "loading", tenant };
    try {
      const [answer, usage] = await Promise.all([call(tenancyCustomerGet, { tenant }), permitted(call(tenancyUsageGet, { days: DAYS }))]);
      view = { kind: "shown", answer, usage: usage?.tenants.find((each) => each.tenant === tenant) };
    } catch (error) {
      view = { kind: "refused", tenant, error: asApiError(error) };
    }
  }

  function retry() {
    if (view.kind === "asking") return;
    void load(view.kind === "shown" ? view.answer.customer.tenant : view.tenant);
  }

  /** Run a change of `busy`'s: `send` answers the page as it now stands. */
  async function change(busy: Busy, send: (answer: CustomerAnswer) => Promise<Partial<Extract<CustomerState, { kind: "shown" }>>>) {
    if (view.kind !== "shown" || view.busy) return;
    const shown = view;
    view = { ...shown, busy, error: undefined, sent: undefined };
    try {
      view = { ...shown, busy: undefined, error: undefined, sent: undefined, ...(await send(shown.answer)) };
    } catch (error) {
      view = { ...shown, busy: undefined, error: asApiError(error) };
    }
  }

  const tenantOf = (answer: CustomerAnswer) => answer.customer.tenant;

  const changes = {
    onplan: (set: PlanSet) =>
      change("plan", async (answer) => {
        await call(tenancyPlanSet, set);
        return { answer: await call(tenancyCustomerGet, { tenant: tenantOf(answer) }) };
      }),
    onsuspend: (reason: string) => change("suspend", async (answer) => ({ answer: await call(tenancySuspend, { tenant: tenantOf(answer), reason }) })),
    onresume: () => change("resume", async (answer) => ({ answer: await call(tenancyResume, { tenant: tenantOf(answer) }) })),
    onwelcome: (days: number) =>
      change("welcome", async (answer) => {
        const sent = await call(tenancyWelcomeSend, { tenant: tenantOf(answer), days });
        return { sent, answer: await call(tenancyCustomerGet, { tenant: tenantOf(answer) }) };
      }),
    onnote: (text: string) =>
      change("note", async (answer) => ({ answer: { ...answer, notes: (await call(tenancyNoteAdd, { tenant: tenantOf(answer), text })).notes } })),
    ondelete: (note: string) =>
      change(`delete:${note}`, async (answer) => ({ answer: { ...answer, notes: (await call(tenancyNoteDelete, { tenant: tenantOf(answer), note })).notes } })),
  };

  function done() {
    if (view.kind === "shown") view = { ...view, sent: undefined };
  }

  // A refusal's `next` may be another page of the hub's own: the browser goes there.
  function next(path: string) {
    window.location.assign(path);
  }

  onMount(() => {
    const tenant = tenantFrom(window.location.search);
    if (tenant) void load(tenant);
  });

  const title = $derived(view.kind === "shown" ? nameOf(view.answer, content.username) : content.title);
</script>

<svelte:head>
  <title>{title} · {shared.title}</title>
</svelte:head>

<CustomerView {view} nav={nav()} onretry={retry} onnext={next} ondone={done} {...changes} />
