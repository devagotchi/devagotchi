<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import RolesView from "./RolesView.svelte";
  import { asStaff, builtinOnly, held, nameTaken, notFound, partial, roles } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Operator/Roles",
    component: RolesView,
  });

  const nav: PageNav = {
    section: "Customers",
    label: "Customers pages",
    tabs: [
      { id: "accounts", label: "Accounts", href: "#accounts" },
      { id: "staff", label: "Staff", href: "#staff" },
      { id: "roles", label: "Roles", href: "#roles", current: true },
    ],
  };
</script>

<Story name="Loading" asChild>
  <RolesView view={{ kind: "loading" }} {nav} />
</Story>

<Story name="Built in only" asChild>
  <RolesView view={{ kind: "shown", roles: builtinOnly }} onmake={() => {}} {nav} />
</Story>

<Story name="Full" asChild>
  <RolesView view={{ kind: "shown", roles }} onmake={() => {}} onedit={() => {}} ondelete={() => {}} {nav} />
</Story>

<Story name="Made" asChild>
  <RolesView view={{ kind: "shown", roles, done: "made" }} onmake={() => {}} onedit={() => {}} ondelete={() => {}} {nav} />
</Story>

<Story name="Name taken" asChild>
  <RolesView view={{ kind: "shown", roles, error: nameTaken }} onmake={() => {}} onedit={() => {}} ondelete={() => {}} onretry={() => {}} {nav} />
</Story>

<Story name="Still held" asChild>
  <RolesView view={{ kind: "shown", roles, error: held }} onmake={() => {}} onedit={() => {}} ondelete={() => {}} onretry={() => {}} {nav} />
</Story>

<Story name="Some permissions" asChild>
  <RolesView view={{ kind: "shown", roles: partial }} onmake={() => {}} onedit={() => {}} ondelete={() => {}} {nav} />
</Story>

<Story name="As staff" asChild>
  <RolesView view={{ kind: "shown", roles: asStaff }} {nav} />
</Story>

<Story name="Refused" asChild>
  <RolesView view={{ kind: "refused", error: notFound }} onnext={() => {}} {nav} />
</Story>
