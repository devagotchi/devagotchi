<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import ConnectionsView from "./ConnectionsView.svelte";
  import { added, keyRefused, list, none, resend, signedOut, unavailable, vaultixSignIn, withVaultix } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Connections",
    component: ConnectionsView,
  });
</script>

<Story name="Loading" asChild>
  <ConnectionsView view={{ kind: "loading" }} />
</Story>

<Story name="Empty" asChild>
  <ConnectionsView view={{ kind: "shown", list: none }} onadd={() => {}} />
</Story>

<Story name="Full" asChild>
  <ConnectionsView view={{ kind: "shown", list }} onadd={() => {}} onremove={() => {}} />
</Story>

<Story name="Adding" asChild>
  <ConnectionsView view={{ kind: "shown", list, adding: true }} />
</Story>

<Story name="Removing" asChild>
  <ConnectionsView view={{ kind: "shown", list, removing: resend.name }} />
</Story>

<Story name="Recorded" asChild>
  <ConnectionsView view={{ kind: "shown", list: added.list, recorded: added.recorded }} onadd={() => {}} onremove={() => {}} />
</Story>

<Story name="Key refused" asChild>
  <ConnectionsView view={{ kind: "shown", list, error: keyRefused }} onretry={() => {}} />
</Story>

<Story name="With Vaultix" asChild>
  <ConnectionsView view={{ kind: "shown", list: withVaultix }} onadd={() => {}} onremove={() => {}} />
</Story>

<Story name="Vaultix refused" asChild>
  <ConnectionsView view={{ kind: "shown", list: withVaultix, error: vaultixSignIn }} onnext={() => {}} onretry={() => {}} />
</Story>

<Story name="Refused" asChild>
  <ConnectionsView view={{ kind: "refused", error: signedOut }} onnext={() => {}} />
</Story>

<Story name="Error" asChild>
  <ConnectionsView view={{ kind: "refused", error: unavailable }} onretry={() => {}} />
</Story>
