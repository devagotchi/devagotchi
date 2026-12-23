<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import "../tokens/build/seeds.original.css";
  import Specimen from "./Specimen.svelte";

  // White-label seed sets (ui.md U20, ADR 0014 point 8): the original ColdLight's palette, teal,
  // green, lime and coral on blue slate (primitive/palette.original.seeds.json), drawn through the
  // same recipes. The build checks every role of it as it checks the default; a product that uses it
  // loads tokens/build/seeds.original.css and sets data-seeds="original".
  const { Story } = defineMeta({
    title: "Foundations/Seed sets",
    parameters: { layout: "fullscreen", docs: { description: { component: "The original ColdLight palette as a seed set, through the same recipes." } } },
  });
</script>

<Story name="The original palette in glass and cyber" asChild>
  <div data-seeds="original">
    <Specimen family="glass" backdrop="grid" />
  </div>
</Story>

<Story name="The original palette in flat vector" asChild>
  <div data-seeds="original">
    <Specimen family="flat" backdrop="glow" parts={["presets", "cards", "buttons", "badges"]} />
  </div>
</Story>
