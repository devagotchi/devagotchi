<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Pulse from "./Pulse.svelte";
  import { meta } from "./Pulse.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Pulse",
    component: Pulse,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const tones = Object.keys(meta.variants.tone.values) as Array<keyof typeof meta.variants.tone.values>;
</script>

<Story name="Every variant" asChild>
  {#each tones as tone (tone)}
    <p><Pulse label={tone} {tone} /></p>
  {/each}
</Story>
