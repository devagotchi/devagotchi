<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Reveal from "./Reveal.svelte";
  import { meta } from "./Reveal.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Reveal",
    component: Reveal,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });
</script>

<Story name="A screen in order" asChild>
  {#each ["Get the service ready", "How it runs", "Customers", "Usage"] as title, step (title)}
    <Reveal {step}><p>{title}</p></Reveal>
  {/each}
</Story>
