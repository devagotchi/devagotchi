<!-- /cloud/customers/roles: reads the roles through the generated client (`authz_roles_get`) and makes, changes and deletes a role of the service's own (RolesView); each change answers with the roles as they now stand. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { authzRoleDelete, authzRoleEdit, authzRoleMake, authzRolesGet, type RolesAnswer } from "../../../../../api/generated/authz.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import { content } from "./content.ts";
  import type { RoleDraft, RolesState } from "./state.ts";
  import RolesView from "./RolesView.svelte";

  let view = $state<RolesState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", roles: await call(authzRolesGet, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  /** Runs one change, marked `busy`, and shows the roles it answers with. */
  async function change(busy: string, done: "made" | "changed" | "deleted", run: () => Promise<RolesAnswer>) {
    if (view.kind !== "shown" || view.busy) return;
    const roles = view.roles;
    view = { kind: "shown", roles, busy };
    try {
      view = { kind: "shown", roles: await run(), done };
    } catch (error) {
      view = { kind: "shown", roles, error: asApiError(error) };
    }
  }

  const make = (draft: RoleDraft) => change("make", "made", () => call(authzRoleMake, draft));
  const edit = (id: string, draft: RoleDraft) => change(id, "changed", () => call(authzRoleEdit, { id, ...draft }));
  const remove = (id: string) => change(id, "deleted", () => call(authzRoleDelete, { id }));

  function next(path: string) {
    window.location.assign(path);
  }

  onMount(load);
</script>

<svelte:head>
  <title>{content.title} · {content.product}</title>
</svelte:head>

<RolesView {view} nav={nav()} onmake={make} onedit={edit} ondelete={remove} onretry={load} onnext={next} />
