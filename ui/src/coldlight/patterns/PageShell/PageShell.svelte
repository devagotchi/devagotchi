<!-- PageShell: every page the same shape. Its name, one line of what it is for, its status and its one main action; its section's pages as link tabs; how it works folded away; then the page. Its variants are in PageShell.variants.ts. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";
  import Disclosure from "../../primitives/Disclosure/Disclosure.svelte";
  import Tabs from "../../primitives/Tabs/Tabs.svelte";
  import { meta, type PageNav, type PageShellWidth } from "./PageShell.variants.ts";

  interface Props extends Omit<HTMLAttributes<HTMLDivElement>, "children" | "title"> {
    title: string;
    summary?: string;
    nav?: PageNav;
    status?: Snippet;
    action?: Snippet;
    helpLabel?: string;
    help?: Snippet;
    width?: PageShellWidth;
    children: Snippet;
  }

  let { title, summary, nav, status, action, helpLabel, help, width = meta.variants.width.default, children, ...rest }: Props = $props();

  // The section's name over the page's, unless the page carries the section's own name.
  const section = $derived(nav?.section && nav.section !== title ? nav.section : undefined);
</script>

<div {...rest} class="page-shell" data-width={width}>
  <header class="head">
    <hgroup class="words">
      {#if section}<p class="section">{section}</p>{/if}
      <h1 class="title">{title}</h1>
      {#if summary}<p class="summary">{summary}</p>{/if}
    </hgroup>
    {#if status || action}
      <div class="side">
        {#if status}<div class="status">{@render status()}</div>{/if}
        {#if action}<div class="action">{@render action()}</div>{/if}
      </div>
    {/if}
  </header>
  {#if nav && nav.tabs.length > 1}
    <Tabs kind="links" label={nav.label} tabs={nav.tabs} />
  {/if}
  {#if help && helpLabel}
    <Disclosure label={helpLabel}>{@render help()}</Disclosure>
  {/if}
  <div class="content">{@render children()}</div>
</div>

<style>
  .page-shell {
    display: grid;
    gap: var(--cl-space-s);
    align-content: start;
    min-inline-size: 0;
    padding: var(--cl-space-m) var(--cl-space-s);
    container-type: inline-size;
  }

  .page-shell[data-width="full"] {
    max-inline-size: none;
  }

  .page-shell[data-width="reading"] {
    max-inline-size: calc(var(--cl-size-measure) + 2 * var(--cl-space-s));
  }

  /* The words take the line; the status and the action sit at its end, and wrap under the words
     when the page is too narrow for both. */
  .head {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs) var(--cl-space-s);
    align-items: center;
    justify-content: space-between;
  }

  .words {
    display: grid;
    flex: 1 1 32ch;
    gap: var(--cl-space-3xs);
    min-inline-size: 0;
    margin: 0;
  }

  .section {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .title {
    margin: 0;
    font: var(--cl-type-heading);
  }

  .summary {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-body);
  }

  .side {
    display: flex;
    flex: none;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: center;
    max-inline-size: 100%;
  }

  .status,
  .action {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: center;
  }

  .content {
    display: grid;
    gap: var(--cl-space-m);
    min-inline-size: 0;
  }

  @container (width < 48ch) {
    .side {
      flex: 1 1 100%;
    }
  }
</style>
