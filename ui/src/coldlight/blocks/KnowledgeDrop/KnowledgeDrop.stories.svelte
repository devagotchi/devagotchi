<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import KnowledgeDrop from "./KnowledgeDrop.svelte";
  import { meta } from "./KnowledgeDrop.variants.ts";

  const { Story } = defineMeta({
    title: "Blocks/KnowledgeDrop",
    component: KnowledgeDrop,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });

  const drop = {
    title: "One owner at a time",
    text: "When an AI takes a ticket it holds it for a few minutes and keeps saying it is still working. While it holds it, nobody else can change that work, so two AIs never undo each other. If it goes quiet, its hold runs out and the ticket goes back on the board: nothing it recorded is lost.",
    refs: [{ label: "How the board works", href: "/docs" }],
  };
</script>

<Story name="Closed" asChild>
  <div class="row"><KnowledgeDrop {...drop} closeLabel="Close" /></div>
</Story>

<Story name="Its own button words" asChild>
  <div class="row"><KnowledgeDrop {...drop} label="Why?" closeLabel="Close" /></div>
</Story>

<Story name="Without references" asChild>
  <div class="row"><KnowledgeDrop {...drop} refs={[]} closeLabel="Close" /></div>
</Story>

<style>
  .row {
    display: flex;
    padding-block-end: var(--cl-space-3xl);
  }
</style>
