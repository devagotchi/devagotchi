<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { backdrops } from "../tokens/build/recipes.ts";

  // The backdrops (ADR 0014 point 4): what a section's content sits over, CSS gradients only. A
  // section's own heading and links sit straight on it, so the ink and the accent are measured on
  // every stop of every backdrop, alone and together (tokens/build/contrast.json).
  const { Story } = defineMeta({
    title: "Foundations/Backdrops",
    parameters: { layout: "fullscreen", docs: { description: { component: "Every backdrop, with words straight on it." } } },
  });
</script>

<Story name="Every backdrop" asChild>
  {#each backdrops as backdrop (backdrop.name)}
    <section class="stage" data-backdrop={backdrop.name} aria-label={backdrop.name}>
      <h2 class="title">{backdrop.name}</h2>
      <p class="line">{backdrop.about}</p>
      <a class="link" href="#top">A link on it</a>
    </section>
  {/each}
</Story>

<style>
  .stage {
    display: grid;
    gap: var(--cl-space-2xs);
    align-content: center;
    min-block-size: var(--cl-size-chart-tall);
    padding: var(--cl-space-l) var(--cl-space-m);
  }

  .title {
    margin: 0;
    font: var(--cl-type-heading);
  }

  .line {
    max-inline-size: 60ch;
    margin: 0;
  }

  .link {
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
  }
</style>
