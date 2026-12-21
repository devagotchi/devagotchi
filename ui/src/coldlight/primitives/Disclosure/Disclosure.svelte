<!-- Disclosure: a line that opens to show more beneath it, and closes again (native details and summary). Its variants are in Disclosure.variants.ts. -->
<script lang="ts">
  import { ChevronDown, ChevronRight } from "@lucide/svelte";
  import type { Snippet } from "svelte";
  import type { HTMLDetailsAttributes } from "svelte/elements";
  import Icon from "../Icon/Icon.svelte";
  import { meta, type DisclosureSurface } from "./Disclosure.variants.ts";

  interface Props extends Omit<HTMLDetailsAttributes, "children" | "open"> {
    label: string;
    detail?: string;
    open?: boolean;
    children: Snippet;
    surface?: DisclosureSurface;
  }

  let { label, detail, open = $bindable(false), children, surface = meta.variants.surface.default, ...rest }: Props = $props();
</script>

<details {...rest} class="disclosure" data-surface={surface} bind:open>
  <summary class="line">
    <Icon of={open ? ChevronDown : ChevronRight} />
    <span class="label">{label}</span>
    {#if detail}
      <span class="detail">{detail}</span>
    {/if}
  </summary>
  <div class="content">{@render children()}</div>
</details>

<style>
  .disclosure {
    display: grid;
    min-inline-size: 0;
    border-radius: var(--cl-radius-m);
  }

  .line {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-3xs) var(--cl-space-2xs);
    min-block-size: var(--cl-size-target);
    padding-inline: var(--cl-space-2xs);
    border-radius: var(--cl-radius-m);
    color: var(--cl-color-fg-default);
    font: var(--cl-type-label);
    list-style: none;
    cursor: pointer;
    transition: background-color var(--cl-duration-fast) var(--cl-easing-standard), color var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .line::-webkit-details-marker {
    display: none;
  }

  .line:hover {
    background: var(--cl-color-bg-soft);
    color: var(--cl-color-accent-fg-lit);
  }

  .line:focus-visible {
    outline: var(--cl-focus-width) solid var(--cl-color-border-focus);
    outline-offset: var(--cl-focus-offset);
  }

  .detail {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .content {
    min-inline-size: 0;
    padding: var(--cl-space-xs) var(--cl-space-2xs) var(--cl-space-2xs);
  }

  .disclosure[data-surface="plain"] {
    background: var(--cl-color-none);
  }

  .disclosure[data-surface="edged"] {
    padding: var(--cl-space-3xs);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    background: var(--cl-color-bg-surface);
  }
</style>
