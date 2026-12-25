<!-- CloudNav: Cloud Admin's section rail, built from the section folders' meta.ts: each section the person may open, with its icon, going to its first page; the section they are in marked. A section's pages are the page's own tabs (PageShell), not listed here. Beside the page on a computer; on a phone a row across the top that scrolls sideways. -->
<script lang="ts">
  import type { LucideIcon } from "@lucide/svelte";
  import { Activity, ChartColumn, Coins, Gauge, Globe, Inbox, LayoutGrid, Server, Settings, UserPlus, Users } from "@lucide/svelte";
  import Icon from "#coldlight/primitives/Icon/Icon.svelte";
  import { cloud } from "./cloud.ts";
  import { sectionAt, type CloudSection } from "./section.ts";

  interface Props {
    sections: CloudSection[];
    /** The current page's path. */
    path: string;
  }

  let { sections, path }: Props = $props();

  const current = $derived(sectionAt(sections, path));

  // On a phone the rail is one row: the section a person is in is scrolled into its view, without
  // moving the page.
  let row: HTMLElement | undefined = $state();
  $effect(() => {
    void current;
    const link = row?.querySelector<HTMLElement>("[aria-current]");
    if (!row || !link) return;
    const box = row.getBoundingClientRect();
    const at = link.getBoundingClientRect();
    if (at.left < box.left || at.right > box.right) row.scrollLeft += at.left - box.left - (box.width - at.width) / 2;
  });

  /** Each section's generic icon, by the name its meta.ts gives. */
  const icons: Record<string, LucideIcon> = { gauge: Gauge, door: UserPlus, inbox: Inbox, people: Users, coins: Coins, chart: ChartColumn, server: Server, gear: Settings, pulse: Activity, globe: Globe };
</script>

<nav class="rail" aria-label={cloud.menu}>
  <ul class="sections" bind:this={row}>
    {#each sections as section (section.folder)}
      {@const here = current?.folder === section.folder}
      <li>
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's own route, from a section's meta.ts (import.meta.glob) -->
        <a class="section" href={section.href} rel={section.pages[0]?.external ? "external" : undefined} aria-current={here ? (path === section.href ? "page" : "location") : undefined}>
          <Icon of={icons[section.icon] ?? LayoutGrid} />
          <span class="label">{section.label}</span>
        </a>
      </li>
    {/each}
  </ul>
</nav>

<style>
  .sections {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .section {
    display: flex;
    gap: var(--cl-space-xs);
    align-items: center;
    min-block-size: var(--cl-size-target);
    padding-inline: var(--cl-space-xs);
    border-inline-start: var(--cl-line-thick) solid var(--cl-color-none);
    border-radius: var(--cl-radius-m);
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-label);
    text-decoration: none;
    white-space: nowrap;
    transition: background-color var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .section:hover {
    background: var(--cl-color-bg-soft);
    color: var(--cl-color-fg-default);
  }

  /* The section a person is in: the accent's bar at its edge, on the surface, raised. */
  .section[aria-current] {
    border-inline-start-color: var(--cl-color-accent-fg);
    background: var(--cl-color-accent-subtle);
    color: var(--cl-color-fg-default);
    box-shadow: var(--cl-elevation-rest);
  }

  /* On a phone the sections are one row that scrolls sideways inside itself, never the page. */
  @media (width <= 88ch) {
    .sections {
      display: flex;
      overflow-x: auto;
      padding: var(--cl-focus-width);
      scrollbar-width: none;
    }

    .section {
      border-inline-start: none;
      border-block-end: var(--cl-line-thick) solid var(--cl-color-none);
      border-radius: var(--cl-radius-m) var(--cl-radius-m) 0 0;
    }

    .section[aria-current] {
      border-block-end-color: var(--cl-color-accent-fg);
      box-shadow: none;
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .section {
      transition: none;
    }
  }
</style>
