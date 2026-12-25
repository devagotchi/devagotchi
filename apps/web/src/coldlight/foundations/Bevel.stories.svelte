<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";

  // Bevel relief (ADR 0012, the original's theme/bevel.css): seven inset stacks of two to seven
  // layers, the lit edge along the top and the shade along the foot, in the palette's light and
  // shade (tokens/composite/bevel.tokens.json).
  const { Story } = defineMeta({
    title: "Foundations/Bevel",
    parameters: { layout: "fullscreen", docs: { description: { component: "The original's seven bevel stacks, in the palette's light and shade." } } },
  });

  const stacks = [
    ["off", "No bevel"],
    ["subtle", "2 layers"],
    ["soft", "3 layers"],
    ["medium", "4 layers"],
    ["pronounced", "5 layers"],
    ["deep", "7 layers"],
    ["pressed", "Inverted"],
  ] as const;
</script>

<Story name="Seven stacks" asChild>
  <section class="band" aria-label="Bevels">
    <div class="tiles">
      {#each stacks as [stack, about] (stack)}
        <div class="tile" data-bevel={stack}><strong>{stack}</strong><span>{about}</span></div>
      {/each}
    </div>
  </section>
</Story>

<style>
  .band {
    padding: var(--cl-space-m) var(--cl-space-s);
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 18ch), 1fr));
    gap: var(--cl-space-m);
  }

  .tile {
    display: grid;
    gap: var(--cl-space-3xs);
    min-block-size: var(--cl-space-3xl);
    padding: var(--cl-space-s);
    border-radius: var(--cl-radius-l);
    background-color: var(--cl-color-bg-soft);
    color: var(--cl-color-fg-default);
  }

  .tile[data-bevel="off"] {
    box-shadow: var(--cl-bevel-off);
  }

  .tile[data-bevel="subtle"] {
    box-shadow: var(--cl-bevel-subtle);
  }

  .tile[data-bevel="soft"] {
    box-shadow: var(--cl-bevel-soft);
  }

  .tile[data-bevel="medium"] {
    box-shadow: var(--cl-bevel-medium);
  }

  .tile[data-bevel="pronounced"] {
    box-shadow: var(--cl-bevel-pronounced);
  }

  .tile[data-bevel="deep"] {
    box-shadow: var(--cl-bevel-deep);
  }

  .tile[data-bevel="pressed"] {
    box-shadow: var(--cl-bevel-pressed);
  }
</style>
