<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";

  // Glass (ADR 0014 point 5, ADR 0015): a floating pane (the glass surface recipe) over each
  // backdrop, its words measured over the backdrop's lightest and darkest stop (tokens/build/
  // contrast.json); and the same pane at the light effects tier, where it is solid. Reduced
  // transparency, more contrast and a browser with no backdrop-filter make it solid too.
  const { Story } = defineMeta({
    title: "Foundations/Glass",
    parameters: { layout: "fullscreen", docs: { description: { component: "A floating glass pane over every backdrop, and its solid fallback." } } },
  });

  const over = ["wash", "glow", "grid", "mesh"] as const;
</script>

<Story name="A pane over every backdrop" asChild>
  <div class="grid">
    {#each over as backdrop (backdrop)}
      <section class="stage" data-backdrop={backdrop} aria-label="Glass over {backdrop}">
        <div class="pane" data-surface="glass">
          <h2 class="title">Over the {backdrop}</h2>
          <p class="line">The words stay clear over the brightest point behind.</p>
          <a class="link" href="#top">See what changed</a>
        </div>
      </section>
    {/each}
  </div>
</Story>

<Story name="The solid fallback" asChild>
  <div class="grid">
    <section class="stage" data-backdrop="grid" aria-label="Glass at the standard tier">
      <div class="pane" data-surface="glass">
        <h2 class="title">Standard</h2>
        <p class="line">Blurred and saturated: what floats.</p>
      </div>
    </section>
    <section class="stage" data-backdrop="grid" data-fx="lite" aria-label="Glass at the light tier">
      <div class="pane" data-surface="glass">
        <h2 class="title">Light</h2>
        <p class="line">Solid: no blur, the same words and edge.</p>
      </div>
    </section>
  </div>
</Story>

<style>
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 36ch), 1fr));
  }

  .stage {
    display: grid;
    place-items: center;
    min-block-size: var(--cl-size-chart-tall);
    padding: var(--cl-space-l) var(--cl-space-s);
  }

  .pane {
    display: grid;
    gap: var(--cl-space-2xs);
    max-inline-size: 34ch;
    padding: var(--cl-space-m);
  }

  .title {
    margin: 0;
    font: var(--cl-type-title);
  }

  .line {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .link {
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
  }
</style>
