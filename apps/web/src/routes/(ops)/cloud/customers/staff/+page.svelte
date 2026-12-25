<!-- /cloud/customers/staff: reads the staff through the generated client (`authz_staff_get`), gives a role for good or until a day (`authz_grant`), takes one away (`authz_revoke`) and makes a one-time link (`tenancy_role_link_make`) (StaffView); a change answers with the staff as they now stand. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { authzGrant, authzRevoke, authzStaffGet, type StaffAnswer } from "../../../../../api/generated/authz.ts";
  import { tenancyRoleLinkMake } from "../../../../../api/generated/tenancy.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "./content.ts";
  import type { StaffState } from "./state.ts";
  import StaffView from "./StaffView.svelte";

  let view = $state<StaffState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", staff: await call(authzStaffGet, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  /** Runs one change, marked `busy`, and shows the staff it answers with. */
  async function change(busy: string, done: "granted" | "revoked", run: () => Promise<StaffAnswer>) {
    if (view.kind !== "shown" || view.busy) return;
    const staff = view.staff;
    view = { kind: "shown", staff, busy };
    try {
      view = { kind: "shown", staff: await run(), done };
    } catch (error) {
      view = { kind: "shown", staff, error: asApiError(error) };
    }
  }

  const grant = (account: string, role: string, until?: number) => change("give", "granted", () => call(authzGrant, { account, role, until: until ?? null }));
  const remove = (account: string, role: string) => change(`${account}:${role}`, "revoked", () => call(authzRevoke, { account, role }));

  async function invite(role: string) {
    if (view.kind !== "shown" || view.busy) return;
    const staff = view.staff;
    view = { kind: "shown", staff, busy: "invite" };
    try {
      view = { kind: "shown", staff, made: await call(tenancyRoleLinkMake, { role }) };
    } catch (error) {
      view = { kind: "shown", staff, error: asApiError(error) };
    }
  }

  function next(path: string) {
    window.location.assign(path);
  }

  onMount(load);
</script>

<svelte:head>
  <title>{content.title} · {content.product}</title>
</svelte:head>

<StaffView {view} nav={nav()} oninvite={invite} ongrant={grant} onremove={remove} onretry={load} onnext={next} />
