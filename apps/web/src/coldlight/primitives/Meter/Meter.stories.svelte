<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Meter from "./Meter.svelte";
  import { meta } from "./Meter.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Meter",
    component: Meter,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const tones = Object.keys(meta.variants.tone.values) as Array<keyof typeof meta.variants.tone.values>;
</script>

<Story name="Every variant" asChild>
  {#each tones as tone (tone)}
    <Meter label={tone} value={60} max={100} valueText="60 of 100" {tone} />
  {/each}
</Story>

<Story name="Shares of a whole" asChild>
  <Meter label="read_file" value={3000} max={4638} valueText="3,000 tokens" />
  <Meter label="read_image" value={1608} max={4638} valueText="1,608 tokens" />
  <Meter label="write_file" value={30} max={4638} valueText="30 tokens" />
</Story>

<Story name="Empty and full" asChild>
  <Meter label="Nothing measured" value={0} max={0} valueText="0 tokens" tone="neutral" />
  <Meter label="Budget used up" value={14436} max={14436} valueText="14,436 of 14,436 tokens" tone="warning" />
</Story>
