<!-- KnowledgeDrop: a short explainer of a practice, in a Popover beside what it is about. -->
<script lang="ts">
  import Popover from "../../primitives/Popover/Popover.svelte";
  import type { PopoverAlign } from "../../primitives/Popover/Popover.variants.ts";

  interface Props {
    title: string;
    text: string;
    refs?: ReadonlyArray<{ label: string; href: string }>;
    label?: string;
    closeLabel: string;
    align?: PopoverAlign;
  }

  let { title, text, refs = [], label, closeLabel, align }: Props = $props();
</script>

<Popover label={label ?? title} {title} {closeLabel} {align}>
  <p class="text">{text}</p>
  {#if refs.length > 0}
    <ul class="refs">
      {#each refs as ref (ref.href + ref.label)}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a reference is the hub's docs or a page on the web, from the hub's knowledge -->
        <li><a class="ref" href={ref.href} target="_blank" rel="noopener">{ref.label}</a></li>
      {/each}
    </ul>
  {/if}
</Popover>

<style>
  .text {
    margin: 0;
  }

  .refs {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: var(--cl-space-xs) 0 0;
    padding: 0;
    list-style: none;
    font: var(--cl-type-small);
  }

  .ref {
    color: var(--cl-color-accent-fg);
  }
</style>
