<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import StaffView from "./StaffView.svelte";
  import { asStaff, console, empty, notFound, staffLink } from "../../fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Operator/Staff",
    component: StaffView,
  });

  const nav: PageNav = {
    section: "Customers",
    label: "Customers pages",
    tabs: [
      { id: "accounts", label: "Accounts", href: "#accounts" },
      { id: "staff", label: "Staff", href: "#staff", current: true },
    ],
  };
</script>

<Story name="Loading" asChild>
  <StaffView view={{ kind: "loading" }} {nav} />
</Story>

<Story name="Empty" asChild>
  <StaffView view={{ kind: "shown", console: empty }} oninvite={() => {}} {nav} />
</Story>

<Story name="Full" asChild>
  <StaffView view={{ kind: "shown", console }} oninvite={() => {}} onremove={() => {}} {nav} />
</Story>

<Story name="Link made" asChild>
  <StaffView view={{ kind: "shown", console, made: staffLink }} oninvite={() => {}} onremove={() => {}} {nav} />
</Story>

<Story name="As staff" asChild>
  <StaffView view={{ kind: "shown", console: asStaff }} {nav} />
</Story>

<Story name="Refused" asChild>
  <StaffView view={{ kind: "refused", error: notFound }} onnext={() => {}} {nav} />
</Story>
