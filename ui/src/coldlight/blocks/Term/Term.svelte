<!-- Term: a word in the text that explains itself in one sentence, through Tooltip. -->
<script lang="ts">
  import Tooltip from "../../primitives/Tooltip/Tooltip.svelte";
  import type { TooltipPlacement } from "../../primitives/Tooltip/Tooltip.variants.ts";

  interface Props {
    word: string;
    text: string;
    placement?: TooltipPlacement;
  }

  let { word, text, placement }: Props = $props();
</script>

<Tooltip {text} {placement}>
  {#snippet children(hint)}
    <button type="button" class="term" {...hint}>{word}</button>
  {/snippet}
</Tooltip>

<style>
  /* A word in a sentence: the text's own font and colour, marked by a dotted underline. */
  .term {
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-decoration: underline dotted;
    text-decoration-color: var(--cl-color-accent-fg);
    text-underline-offset: var(--cl-space-3xs);
    cursor: help;
  }
</style>
