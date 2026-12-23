<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { at } from "#coldlight/testing/story-matrix.ts";
  import HomeView from "./HomeView.svelte";
  import { catalog, fresh, halfway, NOW, offered, signedOut, waiting, working } from "./fixtures.ts";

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

<Story name="Waiting for you" asChild>
  <HomeView view={{ kind: "shown", dashboard: waiting, at: NOW }} catalog={{ kind: "shown", catalog }} now={NOW} {nav} />
</Story>

<!-- The card as a phone shows it: each ask's words over its answer, never squeezed beside it. -->
<Story name="Waiting for you on a phone" asChild globals={at.phone}>
  <HomeView view={{ kind: "shown", dashboard: waiting, at: NOW }} catalog={{ kind: "shown", catalog }} now={NOW} {nav} />
</Story>

<Story name="With the passkey and the same login offered" asChild>
  <HomeView view={{ kind: "shown", dashboard: offered, at: NOW }} catalog={{ kind: "closed" }} now={NOW} {nav} />
</Story>
