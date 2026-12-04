<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import ConnectionsView from "./ConnectionsView.svelte";
  import { added, keyRefused, list, none, resend, signedOut, unavailable, vaultixSignIn, withVaultix } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Connections",
    component: ConnectionsView,
  });
</script>

<Story name="Loading">
  <ConnectionsView view={{ kind: "loading" }} />
</Story>

<Story name="Empty">
  <ConnectionsView view={{ kind: "shown", list: none }} onadd={() => {}} />
</Story>

<Story name="Full">
  <ConnectionsView view={{ kind: "shown", list }} onadd={() => {}} onremove={() => {}} />
</Story>

<Story name="Adding">
  <ConnectionsView view={{ kind: "shown", list, adding: true }} />
</Story>

<Story name="Removing">
  <ConnectionsView view={{ kind: "shown", list, removing: resend.name }} />
</Story>

<Story name="Recorded">
  <ConnectionsView view={{ kind: "shown", list: added.list, recorded: added.recorded }} onadd={() => {}} onremove={() => {}} />
</Story>

<Story name="Key refused">
  <ConnectionsView view={{ kind: "shown", list, error: keyRefused }} onretry={() => {}} />
</Story>

<Story name="With Vaultix">
  <ConnectionsView view={{ kind: "shown", list: withVaultix }} onadd={() => {}} onremove={() => {}} />
</Story>

<Story name="Vaultix refused">
  <ConnectionsView view={{ kind: "shown", list: withVaultix, error: vaultixSignIn }} onnext={() => {}} onretry={() => {}} />
</Story>

<Story name="Refused">
  <ConnectionsView view={{ kind: "refused", error: signedOut }} onnext={() => {}} />
</Story>

<Story name="Error">
  <ConnectionsView view={{ kind: "refused", error: unavailable }} onretry={() => {}} />
</Story>
