<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Button from "../Button/Button.svelte";
  import Tooltip from "./Tooltip.svelte";
  import { meta } from "./Tooltip.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Tooltip",
    component: Tooltip,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const placements = Object.keys(meta.variants.placement.values) as Array<keyof typeof meta.variants.placement.values>;
  const tip = "Run commands, scripts and builds on the machines you connected, and stop them.";
</script>

<Story name="Every placement" asChild>
  {#each placements as placement (placement)}
    <p class="row">
      <Tooltip text={tip} {placement}>
        {#snippet children(hint)}<Button {...hint}>{placement}</Button>{/snippet}
      </Tooltip>
    </p>
  {/each}
</Story>

<Story name="On a switch" asChild>
  <p class="row">
    <Tooltip text={tip}>
      {#snippet children(hint)}
        <label class="switch"><input type="checkbox" checked {...hint} /> Run programs on your machines</label>
      {/snippet}
    </Tooltip>
  </p>
</Story>

<style>
  .row {
    padding-block: var(--cl-space-xl);
    padding-inline: var(--cl-space-xl);
  }

  .switch {
    display: inline-flex;
    align-items: center;
    gap: var(--cl-space-2xs);
    min-block-size: var(--cl-size-target);
  }
</style>
