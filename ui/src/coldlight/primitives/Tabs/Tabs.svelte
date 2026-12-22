<!-- Tabs: one of several panels of the same thing at a time (panels), or the pages of one section, each at its own address (links). Its variants are in Tabs.variants.ts. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";
  import { meta, type Tab, type TabsKind } from "./Tabs.variants.ts";

  interface Props extends Omit<HTMLAttributes<HTMLElement>, "children"> {
    label: string;
    tabs: Tab[];
    kind?: TabsKind;
    selected?: string;
    panel?: Snippet<[string]>;
  }

  let { label, tabs, kind = meta.variants.kind.default, selected = $bindable(), panel, ...rest }: Props = $props();

  const id = $props.id();
  const tabId = (tab: string) => `${id}-tab-${tab}`;
  const panelId = `${id}-panel`;

  const enabled = $derived(tabs.filter((tab) => !tab.disabled));
  // A missing or disabled choice falls back to the first tab that can be chosen.
  const current = $derived(enabled.some((tab) => tab.id === selected) ? selected : enabled[0]?.id);

  const buttons: Record<string, HTMLButtonElement> = {};

  function choose(tab: string) {
    selected = tab;
    buttons[tab]?.focus();
  }

  function onkeydown(event: KeyboardEvent) {
    const at = enabled.findIndex((tab) => tab.id === current);
    const last = enabled.length - 1;
    const next = {
      ArrowRight: at >= last ? 0 : at + 1,
      ArrowLeft: at <= 0 ? last : at - 1,
      Home: 0,
      End: last,
    }[event.key];
    const target = next === undefined ? undefined : enabled[next];
    if (!target) return;
    event.preventDefault();
    choose(target.id);
  }

  // Links: the page shown is scrolled into the row's view on a narrow screen, without moving the page.
  let row: HTMLElement | undefined = $state();
  $effect(() => {
    const here = tabs.find((tab) => tab.current)?.id;
    if (kind !== "links" || !row || here === undefined) return;
    const link = row.querySelector<HTMLElement>('[aria-current="page"]');
    if (!link) return;
    const box = row.getBoundingClientRect();
    const at = link.getBoundingClientRect();
    if (at.left < box.left || at.right > box.right) row.scrollLeft += at.left - box.left - (box.width - at.width) / 2;
  });
</script>

{#if kind === "links"}
  <nav {...rest} class="tabs" data-kind="links" aria-label={label}>
    <ul class="list" bind:this={row}>
      {#each tabs as tab (tab.id)}
        <li class="item">
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the caller gives each address, already resolved -->
          <a class="tab" href={tab.href} aria-current={tab.current ? "page" : undefined} rel={tab.external ? "external" : undefined}>{tab.label}</a>
        </li>
      {/each}
    </ul>
  </nav>
{:else}
  <div {...rest} class="tabs" data-kind="panels">
    <div class="list" role="tablist" aria-label={label}>
      {#each tabs as tab (tab.id)}
        {@const chosen = tab.id === current}
        <button
          bind:this={buttons[tab.id]}
          type="button"
          class="tab"
          role="tab"
          id={tabId(tab.id)}
          aria-selected={chosen}
          aria-controls={chosen ? panelId : undefined}
          tabindex={chosen ? 0 : -1}
          disabled={tab.disabled}
          onclick={() => choose(tab.id)}
          {onkeydown}
        >
          {tab.label}
        </button>
      {/each}
    </div>
    {#if current !== undefined && panel}
      <!-- Each tab gets a fresh panel, so one tab's state never shows under another's name. -->
      {#key current}
        <div class="panel" role="tabpanel" id={panelId} aria-labelledby={tabId(current)} tabindex="0">
          {@render panel(current)}
        </div>
      {/key}
    {/if}
  </div>
{/if}

<style>
  .tabs {
    display: grid;
    gap: var(--cl-space-s);
    min-inline-size: 0;
  }

  /* The row scrolls inside itself instead of widening the page; the padding keeps the focus ring visible. */
  .list {
    display: flex;
    overflow-x: auto;
    margin: 0;
    padding-block-start: calc(var(--cl-focus-width) + var(--cl-focus-offset));
    padding-inline: calc(var(--cl-focus-width) + var(--cl-focus-offset));
    border-block-end: var(--cl-line-thin) solid var(--cl-color-border-default);
    list-style: none;
    scrollbar-width: thin;
  }

  .item {
    display: flex;
    flex: none;
  }

  .tab {
    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: center;
    min-block-size: var(--cl-size-target);
    min-inline-size: var(--cl-size-target);
    padding-inline: var(--cl-space-s);
    border: 0;
    border-block-end: var(--cl-line-thick) solid transparent;
    background: transparent;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-label);
    text-decoration: none;
    white-space: nowrap;
    cursor: pointer;
    transition: color var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .tab:disabled {
    cursor: not-allowed;
    opacity: var(--cl-opacity-disabled);
  }

  .tab:hover:enabled,
  .tabs[data-kind="links"] .tab:hover {
    color: var(--cl-color-fg-default);
  }

  .tabs[data-kind="panels"] .tab[aria-selected="true"],
  .tabs[data-kind="links"] .tab[aria-current="page"] {
    border-block-end-color: var(--cl-color-accent-fg);
    color: var(--cl-color-fg-default);
  }

  .panel {
    min-inline-size: 0;
  }

  @media (prefers-reduced-motion: reduce) {
    .tab {
      transition: none;
    }
  }
</style>
