<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import WaitingView from "./WaitingView.svelte";
  import { asStaff, console, empty, notFound, notPermitted } from "../../fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Operator/Waiting list",
    component: WaitingView,
  });

  const nav: PageNav = { section: "Sign-ups", label: "Sign-ups pages", tabs: [{ id: "waiting", label: "Waiting list", href: "#waiting", current: true }] };
</script>

<Story name="Loading" asChild>
  <WaitingView view={{ kind: "loading" }} {nav} />
</Story>

<Story name="One waiting" asChild>
  <WaitingView view={{ kind: "shown", console }} {nav} flags />
</Story>

<Story name="Letting one in" asChild>
  <WaitingView view={{ kind: "shown", console, busy: "t-6a1f0c2e-0d4b-4f3a-9a51-6c0b9e4f2d11" }} {nav} />
</Story>

<Story name="Nobody waiting" asChild>
  <WaitingView view={{ kind: "shown", console: empty }} {nav} />
</Story>

<Story name="As staff" asChild>
  <WaitingView view={{ kind: "shown", console: asStaff }} {nav} />
</Story>

<Story name="A change refused" asChild>
  <WaitingView view={{ kind: "shown", console, error: notPermitted }} {nav} />
</Story>

<Story name="Not staff" asChild>
  <WaitingView view={{ kind: "refused", error: notFound }} {nav} />
</Story>
