<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import BarChart from "./BarChart.svelte";
  import { meta } from "./BarChart.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/BarChart",
    component: BarChart,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const bars = [
    { label: "read_file", value: 640, valueText: "640 calls" },
    { label: "run", value: 420, valueText: "420 calls" },
    { label: "search_files", value: 180, valueText: "180 calls" },
    { label: "edit_file", value: 90, valueText: "90 calls" },
  ];
</script>

<Story name="Every variant" asChild>
  <BarChart label="series" {bars} colour="series" />
  <BarChart label="accent" {bars} colour="accent" />
</Story>
