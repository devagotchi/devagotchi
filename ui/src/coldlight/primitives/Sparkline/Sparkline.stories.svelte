<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Sparkline from "./Sparkline.svelte";
  import { meta } from "./Sparkline.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Sparkline",
    component: Sparkline,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const tones = Object.keys(meta.variants.tone.values) as Array<keyof typeof meta.variants.tone.values>;
</script>

<Story name="Every variant" asChild>
  {#each tones as tone, index (tone)}
    <Sparkline values={[2, 4, 3, 6, 5, 9, 7, 11 + index]} label={tone} valueText="{11 + index} in the last hour" {tone} />
  {/each}
</Story>

<Story name="Caption hidden beside a figure" asChild>
  <Sparkline values={[2, 4, 3, 6, 5, 9, 7, 12]} label="Sign-ups per day" valueText="12 today" caption="hidden" />
</Story>
