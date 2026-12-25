<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Visual from "./Visual.svelte";
  import { meta } from "./Visual.variants.ts";

  const { Story } = defineMeta({
    title: "Blocks/Visual",
    component: Visual,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const kinds = Object.keys(meta.variants.kind.values) as Array<keyof typeof meta.variants.kind.values>;
  const sizes = Object.keys(meta.variants.size.values) as Array<keyof typeof meta.variants.size.values>;
</script>

<Story name="Every kind" asChild>
  {#each kinds as kind (kind)}
    <Visual {kind} size="large" label={kind} />
  {/each}
</Story>

<Story name="Every size" asChild>
  {#each sizes as size (size)}
    <Visual kind="hub" {size} label={size} />
  {/each}
</Story>
