<!-- Card: a surface that groups one thing. Its variants are in Card.variants.ts: its emphasis picks one of the family's presets (data-depth), and the recipe tier draws it (tokens/recipe/family.<name>.tokens.json), so the same card is flat vector, glass, retro or neumorphic by the family of the section it is in, with no line of its own. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";
  import { depthOf, meta, type CardEmphasis, type CardHeadingLevel } from "./Card.variants.ts";

  interface Props extends Omit<HTMLAttributes<HTMLDivElement>, "children" | "title"> {
    title?: string;
    headingLevel?: CardHeadingLevel;
    description?: string;
    actions?: Snippet;
    children?: Snippet;
    emphasis?: CardEmphasis;
  }

  let {
    title,
    headingLevel = 2,
    description,
    actions,
    children,
    emphasis = meta.variants.emphasis.default,
    ...rest
  }: Props = $props();

  const heading = $derived(`h${headingLevel}`);
</script>

<div {...rest} class="card" data-emphasis={emphasis} data-depth={depthOf[emphasis]}>
  {#if title || description || actions}
    <div class="header">
      {#if title || description}
        <div class="heading">
          {#if title}
            <svelte:element this={heading} class="title">{title}</svelte:element>
          {/if}
          {#if description}
            <p class="description">{description}</p>
          {/if}
        </div>
      {/if}
      {#if actions}
        <div class="actions">{@render actions()}</div>
      {/if}
    </div>
  {/if}
  {#if children}
    <div class="content">{@render children()}</div>
  {/if}
</div>

<style>
  /* The actions sit under the title on a narrow card and beside it on a wide one. Its one column is
     the card's width, never what is inside it: a wide table scrolls inside itself, and nothing pushes
     the card, or the page, wider than the screen (ui.md Q16). Its fill, edge, corners and depth are
     its preset's ([data-depth], the recipe tier): this file holds only its structure. */
  .card {
    container-type: inline-size;
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--cl-space-s);
    padding: var(--cl-space-s);
  }

  .header {
    display: grid;
    gap: var(--cl-space-xs);
  }

  .heading {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .title {
    margin: 0;
    font: var(--cl-type-title);
    text-shadow: var(--cl-text-depth-heading);
  }

  .description {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
  }

  @container (min-inline-size: 40ch) {
    .header {
      grid-template-columns: 1fr auto;
      align-items: start;
    }

    .actions {
      grid-column: 2;
    }
  }
</style>
