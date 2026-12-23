<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import AddressView from "./AddressView.svelte";
  import { done, free, inTheWay, invalidDomain, notYet, open, pending, signIn, unavailable } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Your address",
    component: AddressView,
  });
</script>

<Story name="Loading" asChild>
  <AddressView view={{ kind: "loading" }} />
</Story>

<Story name="Signed out" asChild>
  <AddressView view={{ kind: "refused", error: signIn }} onnext={() => {}} />
</Story>

<Story name="Error" asChild>
  <AddressView view={{ kind: "refused", error: unavailable }} onretry={() => {}} />
</Story>

<Story name="Free plan" asChild>
  <AddressView view={{ kind: "ready", address: free }} onnext={() => {}} />
</Story>

<Story name="Own domain not available yet" asChild>
  <AddressView view={{ kind: "ready", address: notYet }} />
</Story>

<Story name="Own domains off for this person" asChild>
  <AddressView view={{ kind: "ready", address: open }} ownDomains={false} ontake={() => {}} />
</Story>

<Story name="Add a domain" asChild>
  <AddressView view={{ kind: "ready", address: open }} onadd={() => {}} ontake={() => {}} />
</Story>

<Story name="Not a domain" asChild>
  <AddressView view={{ kind: "ready", address: open, error: invalidDomain, on: "add" }} onadd={() => {}} />
</Story>

<Story name="Waiting for records" asChild>
  <AddressView view={{ kind: "ready", address: pending }} oncheck={() => {}} onset={() => {}} onremove={() => {}} />
</Story>

<Story name="Checking" asChild>
  <AddressView view={{ kind: "ready", address: pending, busy: "check:spare-domain.com" }} />
</Story>

<Story name="Records in the way" asChild>
  <AddressView
    view={{ kind: "ready", address: pending, error: inTheWay, on: "spare-domain.com" }}
    onset={() => {}}
    oncheck={() => {}}
  />
</Story>

<Story name="Live" asChild>
  <AddressView view={{ kind: "ready", address: done }} onadd={() => {}} oncheck={() => {}} onremove={() => {}} />
</Story>
