<!-- AppNav: the app's navigation, built from the domains' meta.ts (ui.md U3): each domain the person may see, the current one's tabs, and who is signed in, with their account and, for the hub's owner or an operator, its settings. -->
<script lang="ts">
  import type { SessionAnswer } from "../../api/generated/identity.ts";
  import { nav, shownTo, type NavDomain } from "./shell.ts";

  interface Props {
    domains: NavDomain[];
    /** Who the engine says is signed in; undefined while it is asked. */
    session?: SessionAnswer;
    /** The current page's path. */
    path: string;
  }

  let { domains, session, path }: Props = $props();

  const shown = $derived(shownTo(domains, session));
  const current = $derived(shown.find((domain) => path === `/${domain.folder}` || path.startsWith(`/${domain.folder}/`)));
</script>

<header class="shell">
  <nav class="domains" aria-label={nav.label}>
    {#each shown as domain (domain.folder)}
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own route, from a domain's meta.ts (import.meta.glob) -->
      <a class="link" href={domain.href} aria-current={current?.folder === domain.folder ? "page" : undefined}>{domain.label}</a>
    {/each}
  </nav>
  <div class="who">
    {#if session?.signed_in}
      <span class="note">{nav.signedInAs(session.name ?? nav.you)}</span>
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own account page, served by the engine -->
      <a class="link" href={nav.paths.account}>{nav.account}</a>
      {#if session.settings}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own settings page, served by the engine -->
        <a class="link" href={nav.paths.settings}>{nav.settings}</a>
      {/if}
    {:else if session}
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own sign-in page, served by the engine -->
      <a class="link" href={nav.paths.signIn}>{nav.signIn}</a>
    {/if}
  </div>
  {#if current && current.tabs.length > 1}
    <nav class="tabs" aria-label={nav.tabs(current.label)}>
      {#each current.tabs as tab (tab.folder)}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own route, from a domain's meta.ts (import.meta.glob) -->
        <a class="link" href={tab.href} aria-current={path === tab.href ? "page" : undefined}>{tab.label}</a>
      {/each}
    </nav>
  {/if}
</header>

<style>
  .shell {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--cl-space-xs) var(--cl-space-s);
    padding: var(--cl-space-xs) var(--cl-space-s);
    border-block-end: var(--cl-line-thin) solid var(--cl-color-border);
    background: var(--cl-color-surface);
  }

  .domains,
  .who,
  .tabs {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-xs);
  }

  .tabs {
    flex-basis: 100%;
  }

  .link {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--cl-size-target);
    padding-inline: var(--cl-space-xs);
    color: var(--cl-color-text);
    font: var(--cl-type-label);
    text-decoration: none;
    border-radius: var(--cl-radius-s);
  }

  .link[aria-current="page"] {
    color: var(--cl-color-accent);
    text-decoration: underline;
  }

  .note {
    font: var(--cl-type-small);
    color: var(--cl-color-text-muted);
  }
</style>
