<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import HomeView from "./HomeView.svelte";
  import { catalog, fresh, halfway, NOW, signedOut, working } from "./fixtures.ts";

  const { Story } = defineMeta({
    title: "Pages/Home",
    component: HomeView,
  });

  const nav: PageNav = {
    section: "Home",
    label: "Home pages",
    tabs: [],
  };
</script>

<Story name="Loading" asChild>
  <HomeView view={{ kind: "loading" }} catalog={{ kind: "closed" }} now={NOW} {nav} />
</Story>

<Story name="Signed out" asChild>
  <HomeView view={{ kind: "refused", error: signedOut }} catalog={{ kind: "closed" }} now={NOW} {nav} />
</Story>

<Story name="First visit" asChild>
  <HomeView view={{ kind: "shown", dashboard: fresh, at: NOW }} catalog={{ kind: "shown", catalog }} now={NOW} {nav} />
</Story>

<Story name="Halfway" asChild>
  <HomeView view={{ kind: "shown", dashboard: halfway, at: NOW }} catalog={{ kind: "shown", catalog }} now={NOW} {nav} />
</Story>

<Story name="Working" asChild>
  <HomeView view={{ kind: "shown", dashboard: working, at: NOW }} catalog={{ kind: "shown", catalog }} now={NOW} {nav} />
</Story>
