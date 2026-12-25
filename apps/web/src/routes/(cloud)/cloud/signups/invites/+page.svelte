<!-- /cloud/signups/invites: reads the invites through the generated client, asks the engine about the friendly address for the space an invite makes as staff type (a moment after the last key), previews what one would say to its person, makes one (its code shown this once, its message emailed or shown to hand over) and revokes one (InvitesView); each change answers with what now stands. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { ApiError, call } from "../../../../../api/call.ts";
  import {
    tenancyInviteAddress,
    tenancyInviteMake,
    tenancyInvitePreview,
    tenancyInviteRevoke,
    tenancyInvitesList,
    type InviteAddress,
    type InviteAddressIn,
  } from "../../../../../api/generated/tenancy.ts";
  import { pageNav } from "../../../../page-nav.ts";
  import InvitesView from "./InvitesView.svelte";
  import { content } from "./content.ts";
  import { makeOf, type InviteChoice, type InvitesState } from "./state.ts";

  let view = $state<InvitesState>({ kind: "loading" });
  let address = $state<InviteAddress | undefined>();
  let timer: ReturnType<typeof setTimeout> | undefined;
  let asking = 0;
  const nav = pageNav();

  /** The address as staff type it, asked a moment after the last change; only the latest answer counts. */
  function askAddress(asked: InviteAddressIn) {
    clearTimeout(timer);
    timer = setTimeout(() => {
      const mine = ++asking;
      call(tenancyInviteAddress, asked)
        .then((answer) => {
          if (mine === asking) address = answer;
        })
        .catch(() => {
          if (mine === asking) address = undefined;
        });
    }, 300);
  }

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

  async function preview(choice: InviteChoice) {
    if (view.kind !== "shown" || view.busy) return;
    const invites = view.invites;
    view = { kind: "shown", invites, busy: "preview" };
    try {
      view = { kind: "shown", invites, preview: await call(tenancyInvitePreview, makeOf(choice)) };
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

  onMount(() => {
    void load();
    return () => clearTimeout(timer);
  });
</script>

<svelte:head>
  <title>{content.title}</title>
</svelte:head>

<InvitesView {view} {address} nav={nav()} onmake={make} onpreview={preview} onrevoke={revoke} onretry={load} onaddress={askAddress} />
