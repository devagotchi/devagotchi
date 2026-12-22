<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import InsightsView from "./InsightsView.svelte";
  import { off, week } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Cloud Admin/Activity", component: InsightsView });

  const nav: PageNav = { section: "Activity", label: "Activity pages", tabs: [{ id: "overview", label: "Visitors and sign-ups", href: "#overview", current: true }] };
</script>

<Story name="A week of the service" args={{ view: { kind: "shown", answer: week }, days: 7, nav }} />
<Story name="No measurements kept" args={{ view: { kind: "shown", answer: off }, days: 30, nav }} />
<Story name="Reading" args={{ view: { kind: "loading" }, days: 30, nav }} />
