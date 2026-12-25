<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Donut from "./Donut.svelte";
  import { meta } from "./Donut.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Donut",
    component: Donut,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const parts = [
    { label: "Free", value: 9, valueText: "9 customers" },
    { label: "Pro", value: 3, valueText: "3 customers" },
    { label: "Team", value: 2, valueText: "2 customers" },
    { label: "Comped", value: 1, valueText: "1 customer" },
  ];
</script>

<Story name="Every variant" asChild>
  <Donut label="small" total="15" {parts} size="small" />
  <Donut label="large" total="15" {parts} size="large" />
</Story>
