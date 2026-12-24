<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Popover from "./Popover.svelte";
  import { meta } from "./Popover.variants.ts";

  const { Story } = defineMeta({
    title: "Primitives/Popover",
    component: Popover,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const aligns = Object.keys(meta.variants.align.values) as Array<keyof typeof meta.variants.align.values>;
  const never = [
    "It never sees your password or how you sign in.",
    "It never reaches another person's machines.",
    "It never gets past an approval you have not given.",
  ];
</script>

<Story name="Every alignment" asChild>
  {#each aligns as align (align)}
    <div class="row" data-align={align}>
      <Popover label="What it can never do" title="Whatever its switches say" closeLabel="Close" {align}>
        <ul class="lines">
          {#each never as line (line)}<li>{line}</li>{/each}
        </ul>
      </Popover>
    </div>
  {/each}
</Story>

<Story name="Open above its button" asChild>
  <div class="row foot">
    <Popover label="What it can never do" title="Whatever its switches say" closeLabel="Close" side="above" open>
      <ul class="lines">
        {#each never as line (line)}<li>{line}</li>{/each}
      </ul>
    </Popover>
  </div>
</Story>

<Story name="Open" asChild>
  <div class="row">
    <Popover label="What it can never do" title="Whatever its switches say" closeLabel="Close" open>
      <ul class="lines">
        {#each never as line (line)}<li>{line}</li>{/each}
      </ul>
    </Popover>
  </div>
</Story>

<style>
  .row {
    display: flex;
    padding-block-end: var(--cl-space-3xl);
  }

  .row[data-align="end"] {
    justify-content: flex-end;
  }

  /* A button at the foot: room above it for the panel. */
  .foot {
    padding-block: calc(var(--cl-space-3xl) * 4) 0;
  }

  .lines {
    margin: 0;
    padding-inline-start: var(--cl-space-s);
  }
</style>
