<!-- /cloud/signups/invites: reads the invites through the generated client, makes one (its code shown this once) and revokes one (InvitesView); each change answers with what now stands. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import { tenancyInviteMake, tenancyInviteRevoke, tenancyInvitesList } from "../../../../../api/generated/tenancy.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import InvitesView from "./InvitesView.svelte";
  import { content } from "./content.ts";
  import { makeOf, type InviteChoice, type InvitesState } from "./state.ts";

  let view = $state<InvitesState>({ kind: "loading" });
  const nav = pageNav();

  const asApiError = (error: unknown) => (error instanceof ApiError ? error : new ApiError("ui_error", String(error), undefined, 0));

  async function load() {
    view = { kind: "loading" };
    try {
      view = { kind: "shown", invites: await call(tenancyInvitesList, undefined) };
    } catch (error) {
      view = { kind: "refused", error: asApiError(error) };
    }
  }

  async function make(choice: InviteChoice) {
    if (view.kind !== "shown" || view.busy) return;
    const invites = view.invites;
    view = { kind: "shown", invites, busy: "make" };
    try {
      const made = await call(tenancyInviteMake, makeOf(choice));
      view = { kind: "shown", invites: await call(tenancyInvitesList, undefined), made };
    } catch (error) {
      view = { kind: "shown", invites, error: asApiError(error) };
    }
  }

  async function revoke(id: string) {
    if (view.kind !== "shown" || view.busy) return;
    const invites = view.invites;
    view = { kind: "shown", invites, busy: id };
    try {
      view = { kind: "shown", invites: await call(tenancyInviteRevoke, { id }) };
    } catch (error) {
      view = { kind: "shown", invites, error: asApiError(error) };
    }
  }

  onMount(load);
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<InvitesView {view} nav={nav()} onmake={make} onrevoke={revoke} onretry={load} />
