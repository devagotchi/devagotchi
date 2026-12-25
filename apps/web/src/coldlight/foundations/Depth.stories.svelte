<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { families } from "../tokens/build/recipes.ts";

  // Depth (ADR 0015 point 1): the five parts (ambient, key, fill, contact, rim, with the inner
  // highlight and the deepest drop) and the six steps made of them, as each family draws them; and
  // depth on words. Every value here is a token (tokens/composite/depth.tokens.json).
  const { Story } = defineMeta({
    title: "Foundations/Depth",
    parameters: { layout: "fullscreen", docs: { description: { component: "The five shadow parts and the six steps made of them, in every family." } } },
  });

  const steps = [
    ["ground", "The page"],
    ["rest", "A card at rest"],
    ["raised", "The card a screen is about"],
    ["menu", "A menu"],
    ["overlay", "A dialog"],
    ["float", "What floats"],
    ["pressed", "Sunk in"],
  ] as const;
  const parts = ["ambient", "key", "fill", "contact", "rim", "highlight", "deep"] as const;
  const words = [
    ["offset", "Spring offset"],
    ["emboss", "Embossed"],
    ["glow", "Glowing"],
  ] as const;
</script>

<Story name="The six steps in every family" asChild>
  {#each families as family (family.name)}
    <section class="band" data-family={family.name} data-backdrop={family.needsBackdrop ? "grid" : "none"} aria-label={family.label}>
      <h2 class="label">{family.label}</h2>
      <div class="tiles">
        {#each steps as [step, about] (step)}
          <div class="tile" data-step={step}><strong>{step}</strong><span>{about}</span></div>
        {/each}
      </div>
    </section>
  {/each}
</Story>

<Story name="The five parts" asChild>
  <section class="band" aria-label="The parts">
    <div class="tiles">
      {#each parts as part (part)}
        <div class="tile" data-part={part}><strong>{part}</strong></div>
      {/each}
    </div>
  </section>
</Story>

<Story name="Depth on words" asChild>
  <section class="band" aria-label="Depth on words">
    {#each words as [kind, label] (kind)}
      <p class="words" data-words={kind}>{label}: Ready to ship</p>
    {/each}
  </section>
</Story>

<style>
  .band {
    display: grid;
    gap: var(--cl-space-s);
    padding: var(--cl-space-m) var(--cl-space-s);
  }

  .label {
    margin: 0;
    font: var(--cl-type-title);
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 18ch), 1fr));
    gap: var(--cl-space-m);
  }

  /* Each tile is the family's solid fill and edge; only its depth is the step's. */
  .tile {
    display: grid;
    gap: var(--cl-space-3xs);
    min-block-size: var(--cl-space-3xl);
    padding: var(--cl-space-s);
    border: var(--cl-preset-solid-edge-width) solid var(--cl-preset-solid-edge);
    border-radius: var(--cl-preset-solid-radius);
    background-color: var(--cl-preset-solid-fill);
    background-image: var(--cl-preset-solid-image);
    color: var(--cl-preset-solid-ink);
  }

  .tile[data-step="ground"] {
    box-shadow: var(--cl-depth-ground);
  }

  .tile[data-step="rest"] {
    box-shadow: var(--cl-depth-rest);
  }

  .tile[data-step="raised"] {
    box-shadow: var(--cl-depth-raised);
  }

  .tile[data-step="menu"] {
    box-shadow: var(--cl-depth-menu);
  }

  .tile[data-step="overlay"] {
    box-shadow: var(--cl-depth-overlay);
  }

  .tile[data-step="float"] {
    box-shadow: var(--cl-depth-float);
  }

  .tile[data-step="pressed"] {
    box-shadow: var(--cl-depth-pressed);
  }

  .tile[data-part="ambient"] {
    box-shadow: var(--cl-depth-part-ambient);
  }

  .tile[data-part="key"] {
    box-shadow: var(--cl-depth-part-key);
  }

  .tile[data-part="fill"] {
    box-shadow: var(--cl-depth-part-fill);
  }

  .tile[data-part="contact"] {
    box-shadow: var(--cl-depth-part-contact);
  }

  .tile[data-part="rim"] {
    box-shadow: var(--cl-depth-part-rim);
  }

  .tile[data-part="highlight"] {
    box-shadow: var(--cl-depth-part-highlight);
  }

  .tile[data-part="deep"] {
    box-shadow: var(--cl-depth-part-deep);
  }

  .words {
    margin: 0;
    font: var(--cl-type-heading);
  }

  .words[data-words="offset"] {
    text-shadow: var(--cl-text-depth-offset);
  }

  .words[data-words="emboss"] {
    text-shadow: var(--cl-text-depth-emboss);
  }

  .words[data-words="glow"] {
    text-shadow: var(--cl-text-depth-glow);
  }
</style>
