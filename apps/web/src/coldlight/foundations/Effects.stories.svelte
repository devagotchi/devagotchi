<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { tiers } from "../tokens/build/recipes.ts";
  import Specimen from "./Specimen.svelte";

  // The effects tiers (ADR 0015 point 2): the same section at the light, standard and full tiers. A
  // section asks with data-fx; the person's light tier wins over any section's full. Every story is
  // held to its tier's budget per viewport (testing/effects.ts).
  const { Story } = defineMeta({
    title: "Foundations/Effects",
    parameters: { layout: "fullscreen", docs: { description: { component: "The same section at each effects tier." } } },
  });
</script>

<Story name="Every tier" asChild>
  <div class="tiers">
    {#each tiers as tier (tier.name)}
      <div class="tier" data-fx={tier.name}>
        <p class="about"><strong>{tier.name}</strong>: {tier.about}</p>
        <Specimen family="flat" backdrop="glow" title="Flat vector at the {tier.name} tier" parts={["presets", "toast"]} />
      </div>
    {/each}
  </div>
</Story>

<style>
  .tiers {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 44ch), 1fr));
  }

  .tier {
    display: grid;
    align-content: start;
  }

  .about {
    margin: 0;
    padding: var(--cl-space-s) var(--cl-space-s) 0;
  }
</style>
