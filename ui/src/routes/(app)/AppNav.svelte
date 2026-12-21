<!-- AppNav: the app's side menu, built from the domains' meta.ts (ui.md U3): the brand, each domain the person may see with its icon, the current one raised with the brand's bar and its tabs under it, and who is signed in as their avatar menu (UserMenu): Cloud Admin for the hub's staff, their account, the hub's settings for its owner or an operator, and signing out. Beside the page on a computer; above it, its links in rows, on a phone. -->
<script lang="ts">
  import type { SessionAnswer } from "../../api/generated/identity.ts";
  import UserMenu from "#coldlight/patterns/UserMenu/UserMenu.svelte";
  import { menuOf, nav, shownTo, type NavDomain } from "./shell.ts";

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

  // Each domain's generic icon (its meta.ts names it), drawn as one 24-unit stroke path.
  const icons: Record<string, string> = {
    home: "M4 11l8-7 8 7v8a1 1 0 0 1-1 1h-4v-6H9v6H5a1 1 0 0 1-1-1z",
    server: "M5 4h14a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V6a2 2 0 0 1 2-2zM5 13h14a2 2 0 0 1 2 2v3a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-3a2 2 0 0 1 2-2zM7 7.5h.01M7 16.5h.01",
    bell: "M6 16v-5a6 6 0 0 1 12 0v5l2 2H4zM10 20a2 2 0 0 0 4 0",
    phone: "M8 3h8a2 2 0 0 1 2 2v14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2zM11 18h2",
    board: "M4 5a1 1 0 0 1 1-1h14a1 1 0 0 1 1 1v14a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1zM9.5 4v16M14.5 4v16",
    plug: "M9 3v5M15 3v5M6 8h12v3a6 6 0 0 1-12 0zM12 17v4",
    link: "M10 14a4 4 0 0 0 5.7 0l3-3a4 4 0 0 0-5.7-5.7l-1 1M14 10a4 4 0 0 0-5.7 0l-3 3a4 4 0 0 0 5.7 5.7l1-1",
    message: "M4 5h16v11H8l-4 4z",
    key: "M4 15a4 4 0 1 0 8 0a4 4 0 1 0-8 0zM11 12l9-9M17 6l3 3M15 8l2 2",
    gauge: "M3 15a9 9 0 0 1 18 0M12 15l4-5",
    dot: "M8 12a4 4 0 1 0 8 0a4 4 0 1 0-8 0z",
  };
</script>

<header class="shell">
  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own home route -->
  <a class="brand" href="/home">
    <span class="mark" aria-hidden="true">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="4" y="4" width="16" height="16" rx="5"></rect><circle cx="9.5" cy="11" r="1"></circle><circle cx="14.5" cy="11" r="1"></circle><path d="M9.5 15c1.5 1.2 3.5 1.2 5 0"></path></svg>
    </span>
    Devagotchi
  </a>
  <nav class="domains" aria-label={nav.label}>
    {#each shown as domain (domain.folder)}
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own route, from a domain's meta.ts (import.meta.glob) -->
      <a class="link" href={domain.href} aria-current={current?.folder === domain.folder ? "page" : undefined}>
        <svg class="icon" aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d={icons[domain.icon] ?? icons.dot}></path></svg>{domain.label}</a
      >
    {/each}
  </nav>
  {#if current && current.tabs.length > 1}
    <nav class="tabs" aria-label={nav.tabs(current.label)}>
      {#each current.tabs as tab (tab.folder)}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own route, from a domain's meta.ts (import.meta.glob) -->
        <a class="tab" href={tab.href} aria-current={path === tab.href ? "page" : undefined}>{tab.label}</a>
      {/each}
    </nav>
  {/if}
  <div class="who">
    {#if session?.signed_in}
      <UserMenu
        name={session.name ?? nav.you}
        role={nav.role(session)}
        label={nav.yourMenu}
        closeLabel={nav.close}
        items={menuOf(session)}
        signOut={{ label: nav.signOut, action: nav.paths.signOut }}
      />
    {:else if session}
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the hub's own sign-in page, served by the engine -->
      <a class="link" href={nav.paths.signIn}>{nav.signIn}</a>
    {/if}
  </div>
</header>

<style>
  /* A column beside the page on a computer; on a phone the page wraps under it and its links
     flow in rows (each link at least 22ch, so a 30ch column holds one per row). */
  .shell {
    position: sticky;
    inset-block-start: 0;
    display: flex;
    flex: 1 1 26ch;
    flex-direction: column;
    gap: var(--cl-space-s);
    align-self: flex-start;
    box-sizing: border-box;
    max-inline-size: 30ch;
    padding: var(--cl-space-s) var(--cl-space-xs);
    border-inline-end: var(--cl-line-thin) solid var(--cl-color-border-default);
  }

  .brand {
    display: inline-flex;
    gap: var(--cl-space-xs);
    align-items: center;
    padding-inline: var(--cl-space-3xs);
    color: var(--cl-color-fg-default);
    font: var(--cl-type-title);
    text-decoration: none;
  }

  .mark {
    display: grid;
    place-items: center;
    inline-size: var(--cl-size-target);
    block-size: var(--cl-size-target);
    border-radius: var(--cl-radius-m);
    background: linear-gradient(to bottom right, var(--cl-color-brand-start), var(--cl-color-brand-end));
    color: var(--cl-color-brand-on-fill);
    box-shadow: var(--cl-elevation-rest);
  }

  .mark svg {
    inline-size: 60%;
    block-size: 60%;
  }

  .domains,
  .tabs {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs);
  }

  .link {
    display: flex;
    flex: 1 1 22ch;
    gap: var(--cl-space-xs);
    align-items: center;
    min-block-size: var(--cl-size-target);
    padding-inline: var(--cl-space-xs);
    border-inline-start: var(--cl-line-thick) solid transparent;
    border-radius: var(--cl-radius-m);
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-label);
    text-decoration: none;
  }

  .link:hover {
    background: var(--cl-color-bg-soft);
    color: var(--cl-color-fg-default);
  }

  .link[aria-current="page"] {
    border-inline-start-color: var(--cl-color-accent-fg);
    background: var(--cl-color-bg-surface);
    color: var(--cl-color-fg-default);
    box-shadow: var(--cl-elevation-rest);
  }

  .icon {
    flex: none;
    inline-size: var(--cl-space-s);
    block-size: var(--cl-space-s);
  }

  .tabs {
    padding-inline-start: var(--cl-space-m);
  }

  .tab {
    display: flex;
    flex: 1 1 18ch;
    align-items: center;
    min-block-size: var(--cl-size-target);
    padding-inline: var(--cl-space-xs);
    border-radius: var(--cl-radius-s);
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
    text-decoration: none;
  }

  .tab[aria-current="page"] {
    color: var(--cl-color-accent-fg);
    text-decoration: underline;
  }

  .who {
    margin-block-start: auto;
  }
</style>
