<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import CustomersView from "./CustomersView.svelte";
  import { asStaff, comped, console, empty, notPermitted, notFound, waiting } from "../../fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Operator/Customers",
    component: CustomersView,
  });

  const nav: PageNav = {
    section: "Customers",
    label: "Customers pages",
    tabs: [
      { id: "accounts", label: "Accounts", href: "#accounts", current: true },
      { id: "staff", label: "Staff", href: "#staff" },
    ],
  };
</script>

<Story name="Loading" asChild>
  <CustomersView view={{ kind: "loading" }} {nav} />
</Story>

<Story name="Empty" asChild>
  <CustomersView view={{ kind: "shown", console: empty }} {nav} />
</Story>

<Story name="Full" asChild>
  <CustomersView view={{ kind: "shown", console }} onadmit={() => {}} onplan={() => {}} {nav} />
</Story>

<Story name="A suspended customer" asChild>
  <CustomersView view={{ kind: "shown", console: { ...console, customers: [waiting, { ...comped, suspended_at: 1797000000 }] } }} {nav} />
</Story>

<Story name="Letting in" asChild>
  <CustomersView view={{ kind: "shown", console, busy: waiting.tenant }} {nav} />
</Story>

<Story name="As staff" asChild>
  <CustomersView view={{ kind: "shown", console: asStaff }} {nav} />
</Story>

<Story name="Change refused" asChild>
  <CustomersView view={{ kind: "shown", console: asStaff, error: notPermitted }} onretry={() => {}} {nav} />
</Story>

<Story name="Refused" asChild>
  <CustomersView view={{ kind: "refused", error: notFound }} onnext={() => {}} {nav} />
</Story>
