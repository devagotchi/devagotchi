<!-- CloudNav: Cloud Admin's left menu, built from the section folders' meta.ts: each section, its pages nested under it, the current page marked. On a narrow screen it runs across the top and scrolls. -->
<script lang="ts">
  import { cloud } from "./cloud.ts";
  import { sectionAt, type CloudSection } from "./section.ts";

  interface Props {
    sections: CloudSection[];
    /** The current page's path. */
    path: string;
  }

  let { sections, path }: Props = $props();

  const current = $derived(sectionAt(sections, path));
</script>

<nav class="nav" aria-label={cloud.menu}>
  <ul class="sections">
    {#each sections as section (section.folder)}
      <li class="section" data-current={current?.folder === section.folder || undefined}>
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's own route, from a section's meta.ts (import.meta.glob) -->
        <a class="head" href={section.href} rel={section.pages[0]?.external ? "external" : undefined} aria-current={section.pages.length === 1 && path === section.href ? "page" : undefined}>
          <span class="mark" aria-hidden="true"></span>{section.label}
        </a>
        {#if section.pages.length > 1}
          <ul class="pages" aria-label={cloud.pagesOf(section.label)}>
            {#each section.pages as page (page.folder)}
              <li>
                <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's own route or the hub's settings page, from a section's meta.ts -->
                <a class="page" href={page.href} rel={page.external ? "external" : undefined} aria-current={path === page.href ? "page" : undefined}>{page.label}</a>
              </li>
            {/each}
          </ul>
        {/if}
      </li>
    {/each}
  </ul>
</nav>

<style>
  .nav {
    container-type: inline-size;
  }

  .sections,
  .pages {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .sections {
    gap: var(--cl-space-s);
  }

  .head,
  .page {
    display: flex;
    align-items: center;
    gap: var(--cl-space-xs);
    min-block-size: var(--cl-size-target);
    padding-inline: var(--cl-space-xs);
    border-radius: var(--cl-radius-m);
    color: var(--cl-color-fg-default);
    text-decoration: none;
    transition:
      background-color var(--cl-duration-fast) var(--cl-easing-standard),
      translate var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .head {
    font: var(--cl-type-label);
  }

  .page {
    margin-inline-start: var(--cl-space-m);
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .head:hover,
  .page:hover {
    background: var(--cl-color-bg-soft);
    translate: var(--cl-line-thick) 0;
  }

  /* The section a person is in: its mark lit; the page they are on: the accent's surface, raised. */
  .mark {
    inline-size: var(--cl-space-xs);
    block-size: var(--cl-space-xs);
    border-radius: var(--cl-radius-pill);
    background: var(--cl-color-border-default);
  }

  .section[data-current] .mark {
    background: var(--cl-color-accent-fg);
    box-shadow: var(--cl-elevation-rest);
  }

  [aria-current="page"] {
    background: var(--cl-color-accent-subtle);
    color: var(--cl-color-fg-default);
    box-shadow: var(--cl-elevation-rest);
  }
</style>
