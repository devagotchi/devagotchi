<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import CountUp from "./CountUp.svelte";
  import { meta } from "./CountUp.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/CountUp",
    component: CountUp,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const sizes = Object.keys(meta.variants.size.values) as Array<keyof typeof meta.variants.size.values>;
</script>

<Story name="Every variant" asChild>
  {#each sizes as size (size)}
    <p><CountUp value={1240} {size} /></p>
  {/each}
</Story>

<Story name="A share" asChild>
  <CountUp value={98} suffix="%" size="hero" />
</Story>
