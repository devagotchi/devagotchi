<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import CustomerView from "./CustomerView.svelte";
  import { fixtures } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Cloud/Customers/A customer", component: CustomerView, parameters: { layout: "fullscreen" } });

  const nav: PageNav = {
    section: "Customers",
    label: "Customers pages",
    tabs: [
      { id: "accounts", label: "Accounts", href: "#accounts" },
      { id: "customer", label: "A customer", href: "#customer", current: true },
      { id: "add", label: "Add a customer", href: "#add" },
    ],
  };
</script>

<Story name="No customer chosen" args={{ view: { kind: "asking" }, nav }} />
<Story name="Loading" args={{ view: { kind: "loading", tenant: fixtures.added.customer.tenant }, nav }} />
<Story name="Added directly not signed in" args={{ view: { kind: "shown", answer: fixtures.added }, nav }} />
<Story name="Active with machines and apps" args={{ view: { kind: "shown", answer: fixtures.active, usage: fixtures.usage }, nav }} />
<Story name="Suspended" args={{ view: { kind: "shown", answer: fixtures.suspended, usage: fixtures.usage }, nav }} />
<Story name="View only" args={{ view: { kind: "shown", answer: fixtures.viewOnly }, nav }} />
<Story name="Not secured" args={{ view: { kind: "shown", answer: fixtures.unsecured }, nav }} />
<Story name="Suspending" args={{ view: { kind: "shown", answer: fixtures.active, busy: "suspend" }, nav }} />
<Story name="A welcome to hand over" args={{ view: { kind: "shown", answer: fixtures.added, sent: fixtures.sent }, nav }} />
<Story name="A welcome emailed" args={{ view: { kind: "shown", answer: fixtures.added, sent: fixtures.emailed }, nav }} />
<Story name="Welcome not needed" args={{ view: { kind: "shown", answer: fixtures.added, error: fixtures.notNeeded }, nav }} />
<Story name="Own space refused" args={{ view: { kind: "shown", answer: fixtures.active, error: fixtures.ownSpace }, nav }} />
<Story name="Change not permitted" args={{ view: { kind: "shown", answer: fixtures.viewOnly, error: fixtures.notPermitted }, nav }} />
<Story name="Note not yours" args={{ view: { kind: "shown", answer: fixtures.active, error: fixtures.notYours }, nav }} />
<Story name="Read not permitted" args={{ view: { kind: "refused", tenant: fixtures.active.customer.tenant, error: fixtures.readRefused }, nav }} />
<Story name="No such customer" args={{ view: { kind: "refused", tenant: "t-00000000-0000-4000-8000-000000000000", error: fixtures.unknown }, nav }} />
<Story name="Store unreachable" args={{ view: { kind: "refused", tenant: fixtures.active.customer.tenant, error: fixtures.store }, nav }} />
