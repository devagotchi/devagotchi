<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Disclosure from "./Disclosure.svelte";
  import { meta } from "./Disclosure.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Disclosure",
    component: Disclosure,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const surfaces = Object.keys(meta.variants.surface.values) as Array<keyof typeof meta.variants.surface.values>;
</script>

<Story name="Every variant" asChild>
  {#each surfaces as surface (surface)}
    <Disclosure label="What happened" detail="3 events" {surface}>
      <ul>
        <li>claude took it, 12 min ago</li>
        <li>claude left a note, 8 min ago</li>
        <li>claude finished it, 1 min ago</li>
      </ul>
    </Disclosure>
  {/each}
</Story>

<Story name="Open" asChild>
  <Disclosure label="What happened" detail="3 events" surface="edged" open>
    <p>claude took it, 12 min ago.</p>
  </Disclosure>
</Story>
