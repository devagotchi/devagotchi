<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import PlansView from "./PlansView.svelte";
  import { notFound, notPermitted, plansAsStaff, plansFromSite, plansSaved } from "../../fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Operator/Plans",
    component: PlansView,
  });

  const nav: PageNav = { section: "Revenue", label: "Revenue pages", tabs: [{ id: "plans", label: "Plans & prices", href: "#plans", current: true }] };
</script>

<Story name="Loading" asChild>
  <PlansView view={{ kind: "loading" }} {nav} />
</Story>

<Story name="Saved" asChild>
  <PlansView view={{ kind: "shown", plans: plansSaved }} {nav} />
</Story>

<Story name="From the site file" asChild>
  <PlansView view={{ kind: "shown", plans: plansFromSite }} {nav} />
</Story>

<Story name="Saving" asChild>
  <PlansView view={{ kind: "shown", plans: plansSaved, busy: true }} {nav} />
</Story>

<Story name="Just saved" asChild>
  <PlansView view={{ kind: "shown", plans: plansSaved, done: true }} {nav} />
</Story>

<Story name="Save refused" asChild>
  <PlansView view={{ kind: "shown", plans: plansSaved, error: notPermitted }} {nav} />
</Story>

<Story name="As staff" asChild>
  <PlansView view={{ kind: "shown", plans: plansAsStaff }} {nav} />
</Story>

<Story name="Not staff" asChild>
  <PlansView view={{ kind: "refused", error: notFound }} {nav} />
</Story>
