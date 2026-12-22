<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import StaffView from "./StaffView.svelte";
  import { asStaff, beyond, empty, lead, notFound, staff, staffLink } from "./fixtures.ts";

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
      { id: "roles", label: "Roles", href: "#roles" },
    ],
  };

  /** A fixed now, so the stories read the same every day. */
  const now = 1797000000;
</script>

<Story name="Loading" asChild>
  <StaffView view={{ kind: "loading" }} {nav} {now} />
</Story>

<Story name="Empty" asChild>
  <StaffView view={{ kind: "shown", staff: empty }} oninvite={() => {}} {nav} {now} />
</Story>

<Story name="Full" asChild>
  <StaffView view={{ kind: "shown", staff }} oninvite={() => {}} ongrant={() => {}} onremove={() => {}} {nav} {now} />
</Story>

<Story name="Given" asChild>
  <StaffView view={{ kind: "shown", staff, done: "granted" }} oninvite={() => {}} ongrant={() => {}} onremove={() => {}} {nav} {now} />
</Story>

<Story name="Link made" asChild>
  <StaffView view={{ kind: "shown", staff, made: staffLink }} oninvite={() => {}} ongrant={() => {}} onremove={() => {}} {nav} {now} />
</Story>

<Story name="Past your permissions" asChild>
  <StaffView view={{ kind: "shown", staff: lead, error: beyond }} oninvite={() => {}} ongrant={() => {}} onremove={() => {}} onretry={() => {}} {nav} {now} />
</Story>

<Story name="As staff" asChild>
  <StaffView view={{ kind: "shown", staff: asStaff }} {nav} {now} />
</Story>

<Story name="Refused" asChild>
  <StaffView view={{ kind: "refused", error: notFound }} onnext={() => {}} {nav} {now} />
</Story>
