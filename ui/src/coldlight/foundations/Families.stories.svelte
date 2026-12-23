<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Specimen from "./Specimen.svelte";

  // Each visual family drawn whole (ADR 0014): its surfaces, presets, cards, buttons in every state,
  // fields, badges, a toast and a glass header over its section's backdrop, in light and dark. The
  // operator approves a family by looking at it here (ADR 0012, accepted with).
  const { Story } = defineMeta({
    title: "Foundations/Families",
    parameters: {
      layout: "fullscreen",
      docs: { description: { component: "Every visual family, drawn whole by the recipe tier: one attribute on a section (data-family) and everything inside follows." } },
    },
  });
</script>

<Story name="Flat vector" asChild>
  <Specimen family="flat" backdrop="wash" />
</Story>

<Story name="Glass and cyber" asChild>
  <Specimen family="glass" backdrop="grid" />
</Story>

<Story name="Glass over glow" asChild>
  <Specimen family="glass" backdrop="glow" />
</Story>

<Story name="Retro vector" asChild>
  <Specimen family="retro" backdrop="none" />
</Story>

<Story name="Neumorphic" asChild>
  <Specimen family="neuro" backdrop="none" />
</Story>

<Story name="Retro and glass side by side" asChild>
  <div class="pair">
    <Specimen family="retro" backdrop="none" parts={["cards", "buttons", "badges"]} />
    <Specimen family="glass" backdrop="grid" parts={["cards", "buttons", "badges", "toast"]} />
  </div>
</Story>

<style>
  .pair {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 60ch), 1fr));
  }
</style>
