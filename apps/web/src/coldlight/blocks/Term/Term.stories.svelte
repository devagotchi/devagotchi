<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import Term from "./Term.svelte";
  import { meta } from "./Term.variants.ts";

  const { Story } = defineMeta({
    title: "Blocks/Term",
    component: Term,
    parameters: { docs: { description: { component: `${meta.summary} ${meta.use}` } } },
  });
</script>

<Story name="In a sentence" asChild>
  <p class="line">
    Each machine runs a <Term word="broker" text="The small program on each machine that runs what your AI asks and keeps a job going even when the AI disconnects." />,
    and the board gives every <Term word="ticket" text="One piece of work on the board, small enough to finish and check." placement="below" /> one owner at a time.
  </p>
</Story>

<style>
  .line {
    padding-block: var(--cl-space-3xl);
  }
</style>
