<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Badge from "./Badge.svelte";
  import { meta } from "./Badge.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Badge",
    component: Badge,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const tones = Object.keys(meta.variants.tone.values) as Array<keyof typeof meta.variants.tone.values>;
</script>

<Story name="Every variant" asChild>
  <p>
    {#each tones as tone (tone)}
      <Badge {tone}>{tone}</Badge>
    {/each}
  </p>
</Story>

<Story name="Beside a name" asChild>
  <p>office-pc <Badge tone="success">Online</Badge></p>
  <p>web-1 <Badge tone="warning">Offline for 3 days</Badge></p>
  <p>deploy-hub <Badge tone="pending">Waiting for approval</Badge></p>
</Story>

<Story name="A long state wraps" asChild>
  <p>
    example-company.com <Badge tone="warning">Waiting for the domain's nameservers to point at the provider you chose</Badge>
  </p>
</Story>
