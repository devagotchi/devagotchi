<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import InsightsView from "./InsightsView.svelte";
  import { off, week } from "./fixtures.ts";

  const { Story } = defineMeta({ title: "Pages/Cloud Admin/Insights", component: InsightsView });
</script>

<Story name="A week of the service" args={{ view: { kind: "shown", answer: week }, days: 7 }} />
<Story name="No measurements kept" args={{ view: { kind: "shown", answer: off }, days: 30 }} />
<Story name="Reading" args={{ view: { kind: "loading" }, days: 30 }} />
