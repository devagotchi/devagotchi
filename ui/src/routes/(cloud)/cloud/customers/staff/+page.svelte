<!-- /cloud/customers/staff: reads the operator console through the generated client, makes a one-time role link and takes a role away (StaffView); a removal answers with the console as it now stands. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { tenancyConsoleGet, tenancyRoleLinkMake, tenancyRoleRemove } from "../../../../../api/generated/tenancy.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "../../content.ts";
  import type { ConsoleState } from "../../state.ts";
  import StaffView from "./StaffView.svelte";

  let view = $state<ConsoleState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", console: await call(tenancyConsoleGet, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function invite(role: string) {
    if (view.kind !== "shown" || view.busy) return;
    const console = view.console;
    view = { kind: "shown", console, busy: "invite" };
    try {
      view = { kind: "shown", console, made: await call(tenancyRoleLinkMake, { role }) };
    } catch (error) {
      view = { kind: "shown", console, error: asApiError(error) };
    }
  }

  async function remove(account: string, role: string) {
    if (view.kind !== "shown" || view.busy) return;
    const console = view.console;
    view = { kind: "shown", console, busy: `${account}:${role}` };
    try {
      view = { kind: "shown", console: await call(tenancyRoleRemove, { account, role }) };
    } catch (error) {
      view = { kind: "shown", console, error: asApiError(error) };
    }
  }

  function next(path: string) {
    window.location.assign(path);
  }

  onMount(load);
</script>

<svelte:head>
  <title>{content.staff.title} · {content.title}</title>
</svelte:head>

<StaffView {view} nav={nav()} oninvite={invite} onremove={remove} onretry={load} onnext={next} />
