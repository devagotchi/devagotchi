<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";

  // Glow emission (ADR 0012, the original's theme/glow.css): halos in the palette's colours, never
  // text and never the only sign of anything; coral only for stop and failed. The light tier and
  // forced colours draw none (tokens/composite/glow.tokens.json).
  const { Story } = defineMeta({
    title: "Foundations/Glow",
    parameters: { layout: "fullscreen", docs: { description: { component: "Glows in spring, mint, lime and coral, and the glow preset in every family." } } },
  });

  const glows = [
    ["spring", "The brand, the main action lit"],
    ["mint", "Live and done"],
    ["lime", "New and waiting"],
    ["coral", "Stop and failed only"],
    ["wide", "Two rings, tight and wide"],
  ] as const;
</script>

<Story name="Every glow" asChild>
  <section class="band" aria-label="Glows">
    <div class="tiles">
      {#each glows as [glow, about] (glow)}
        <div class="tile" data-glow={glow}><strong>{glow}</strong><span>{about}</span></div>
      {/each}
    </div>
  </section>
</Story>

<Story name="The glow preset" asChild>
  <section class="band" aria-label="The glow preset">
    <div class="tiles">
      <div class="tile" data-depth="glow"><strong>Live now</strong><span>The card the person should look at.</span></div>
    </div>
  </section>
</Story>

<style>
  .band {
    padding: var(--cl-space-l) var(--cl-space-m);
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 20ch), 1fr));
    gap: var(--cl-space-l);
  }

  .tile {
    display: grid;
    gap: var(--cl-space-3xs);
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background-color: var(--cl-color-bg-surface);
    color: var(--cl-color-fg-default);
  }

  .tile[data-glow="spring"] {
    box-shadow: var(--cl-glow-spring);
  }

  .tile[data-glow="mint"] {
    box-shadow: var(--cl-glow-mint);
  }

  .tile[data-glow="lime"] {
    box-shadow: var(--cl-glow-lime);
  }

  .tile[data-glow="coral"] {
    box-shadow: var(--cl-glow-coral);
  }

  .tile[data-glow="wide"] {
    box-shadow: var(--cl-glow-wide);
  }
</style>
