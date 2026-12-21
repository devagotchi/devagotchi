<!-- AppNav: the app's navigation, built from the domains' meta.ts (ui.md U3). On a computer, the side menu: the brand, each domain the person may see with its icon, the current one raised with the brand's bar and its tabs under it, and who is signed in as their avatar menu (UserMenu): Cloud Admin for the hub's staff, their account, the hub's settings for its owner or an operator, and signing out. On a phone (shell.ts PHONE), a slim bar over the page (the brand, the current domain's tabs, the avatar) and a tab bar at the foot of the screen: the first four domains, each with its count when one is given, and More, which opens the Go-to sheet: every domain and its tabs, the person's own places, and a search that finds any of them by name. There, a swipe sideways on a tab's page goes to the next or previous tab, and a swipe up on the tab bar opens the sheet (motion/gestures.ts); each is also a tap. -->
<script lang="ts">
  import type { SessionAnswer } from "../../api/generated/identity.ts";
  import { slideIn, swipeBetween, swipeUp, type Way } from "#coldlight/motion/gestures.ts";
  import { interaction } from "#coldlight/motion/interaction.ts";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Sheet from "#coldlight/primitives/Sheet/Sheet.svelte";
  import UserMenu from "#coldlight/patterns/UserMenu/UserMenu.svelte";
  import { barOf, currentOf, find, menuOf, nav, neighbourOf, PHONE, placesOf, shownTo, type NavDomain, type Place } from "./shell.ts";

  interface Props {
    domains: NavDomain[];
    /** Who the engine says is signed in; undefined while it is asked. */
    session?: SessionAnswer;
    /** The current page's path. */
    path: string;
    /** The page beside the navigation: on a phone, a swipe sideways on it goes to the next or previous tab. */
    page?: HTMLElement;
    /** What waits in a domain, by its folder: its tab shows the count; none, or 0, shows nothing. */
    counts?: Partial<Record<string, number>>;
    /** Whether the Go-to sheet is open. Bindable. */
    goTo?: boolean;
    /** The words in the Go-to sheet's search. Bindable. */
    query?: string;
  }

  let { domains, session, path, page, counts = {}, goTo = $bindable(false), query = $bindable("") }: Props = $props();

  const id = $props.id();
  const shown = $derived(shownTo(domains, session));
  const current = $derived(currentOf(shown, path));
  const bar = $derived(barOf(shown));
  /** The current domain's place in the tab bar; -1 when it is under More, or there is none. */
  const here = $derived(bar.tabs.findIndex((domain) => domain.folder === current?.folder));
  const places = $derived(placesOf(shown, session));
  const own = $derived(places.filter((place) => place.kind === "account" || place.kind === "sign-out"));
  const words = $derived(query.trim());
  const found = $derived(find(places, words));
  /** What waits under More: the counts of the domains it holds. */
  const waitingInMore = $derived(bar.more.reduce((sum, domain) => sum + (counts[domain.folder] ?? 0), 0));

  // Each domain's generic icon (its meta.ts names it), drawn as one 24-unit stroke path; `more` is
  // the Go-to sheet's.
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
    more: "M5 4h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM15 4h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1zM5 14h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1zM15 14h4a1 1 0 0 1 1 1v4a1 1 0 0 1-1 1h-4a1 1 0 0 1-1-1v-4a1 1 0 0 1 1-1z",
  };

  // Whether the shell is a phone's (the CSS lays it out by the same query): only then do the
  // gestures listen.
  let phone = $state(false);
  $effect(() => {
    const media = window.matchMedia(PHONE);
    phone = media.matches;
    const change = () => (phone = media.matches);
    media.addEventListener("change", change);
    return () => media.removeEventListener("change", change);
  });

  let tabBar: HTMLElement | undefined = $state();
  /** The side the next page comes in from, once its path arrives. */
  let arriving: Way | undefined;

  /** A tab of the bar was chosen: its page comes in from its side. */
  function reached(index: number) {
    if (phone && here >= 0 && index !== here) arriving = index > here ? "next" : "prev";
  }

  /** A swipe goes to the neighbouring tab by pressing it, so both ways are one. */
  function go(way: Way) {
    const to = neighbourOf(bar.tabs, path, way);
    if (to) tabBar?.querySelector<HTMLAnchorElement>(`a[data-folder="${to.folder}"]`)?.click();
  }

  $effect(() => {
    if (!phone || !page) return;
    return swipeBetween(page, { has: (way) => neighbourOf(bar.tabs, path, way) !== undefined, go });
  });

  $effect(() => {
    void path;
    const way = arriving;
    arriving = undefined;
    if (way && page) slideIn(page, way);
  });

  /** Opens the Go-to sheet with an empty search. */
  function open() {
    query = "";
    goTo = true;
  }

  /** A place was chosen in the sheet: it closes as the page changes. */
  function followed() {
    goTo = false;
  }

  let results: HTMLElement | undefined = $state();

  /** Enter in the search goes to the first place found. */
  function first(event: SubmitEvent) {
    event.preventDefault();
    results?.querySelector<HTMLAnchorElement>("a")?.click();
  }

  function isHere(place: Place): boolean {
    if (place.kind === "domain") return current?.folder === place.folder;
    return path === place.href;
  }
</script>

{#snippet icon(name: string | undefined, kind: string)}
  <svg class={kind} aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d={icons[name ?? "dot"] ?? icons.dot}></path></svg>
{/snippet}

{#snippet row(place: Place)}
  {#if place.kind === "sign-out"}
    <form class="out" method="post" action={place.href}>
      <button class="row" type="submit"><span class="row-label">{place.label}</span></button>
    </form>
  {:else}
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own routes from the domains' meta.ts, and the hub's own pages given by shell.ts -->
    <a class="row" href={place.href} aria-current={isHere(place) ? "page" : undefined} data-sveltekit-reload={place.switch ? "" : undefined} onclick={followed}>
      {#if place.icon}{@render icon(place.icon, "row-icon")}{/if}
      <span class="row-words">
        <span class="row-label">{place.label}</span>
        {#if place.group ?? place.detail}<span class="row-detail">{place.group ?? place.detail}</span>{/if}
      </span>
    </a>
  {/if}
{/snippet}

<header class="shell">
  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own home route -->
  <a class="brand" href="/home">
    <span class="mark" aria-hidden="true">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><rect x="4" y="4" width="16" height="16" rx="5"></rect><circle cx="9.5" cy="11" r="1"></circle><circle cx="14.5" cy="11" r="1"></circle><path d="M9.5 15c1.5 1.2 3.5 1.2 5 0"></path></svg>
    </span>
    {nav.brand}
  </a>
  <nav class="domains" aria-label={nav.label}>
    {#each shown as domain (domain.folder)}
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own route, from a domain's meta.ts (import.meta.glob) -->
      <a class="link" href={domain.href} aria-current={current?.folder === domain.folder ? "page" : undefined}>
        {@render icon(domain.icon, "icon")}{domain.label}</a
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

<nav class="bar" aria-label={nav.bar} bind:this={tabBar} {@attach swipeUp(open)}>
  {#each bar.tabs as domain, index (domain.folder)}
    {@const count = counts[domain.folder] ?? 0}
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own route, from a domain's meta.ts (import.meta.glob) -->
    <a href={domain.href}
      class="item"
      data-folder={domain.folder}
      aria-current={current?.folder === domain.folder ? "page" : undefined}
      aria-label={count > 0 ? nav.count.read(domain.label, count) : undefined}
      onclick={() => reached(index)}
      {@attach interaction("tap")}
    >
      <span class="pill" data-layer="surface"><span class="wave" data-layer="wave"></span></span>
      <span class="face" data-layer="content">
        <span class="glyph">
          {@render icon(domain.icon, "glyph-icon")}
          {#if count > 0}<span class="count" aria-hidden="true">{nav.count.shown(count)}</span>{/if}
        </span>
        <span class="name">{domain.label}</span>
      </span>
    </a>
  {/each}
  <button
    class="item"
    type="button"
    aria-haspopup="dialog"
    aria-expanded={goTo}
    aria-label={waitingInMore > 0 ? nav.count.read(nav.more, waitingInMore) : undefined}
    data-here={here < 0 && current ? "" : undefined}
    onclick={open}
    {@attach interaction("tap")}
  >
    <span class="pill" data-layer="surface"><span class="wave" data-layer="wave"></span></span>
    <span class="face" data-layer="content">
      <span class="glyph">
        {@render icon("more", "glyph-icon")}
        {#if waitingInMore > 0}<span class="count" aria-hidden="true">{nav.count.shown(waitingInMore)}</span>{/if}
      </span>
      <span class="name">{nav.more}</span>
    </span>
  </button>
</nav>

<Sheet bind:open={goTo} title={nav.goTo} closeLabel={nav.close}>
  <form class="find" role="search" onsubmit={first}>
    <Field type="search" label={nav.find} bind:value={query} autocomplete="off" enterkeyhint="go" />
  </form>
  {#if words}
    {#if found.length > 0}
      <ul class="rows" aria-label={nav.results(words)} bind:this={results}>
        {#each found as place (place.key)}
          <li>{@render row(place)}</li>
        {/each}
      </ul>
    {:else}
      <p class="none" role="status">{nav.none(words)}</p>
    {/if}
  {:else}
    <section class="group" aria-labelledby="{id}-places">
      <h3 class="group-title" id="{id}-places">{nav.places}</h3>
      <ul class="places">
        {#each shown as domain (domain.folder)}
          {@const count = counts[domain.folder] ?? 0}
          <li>
            <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own route, from a domain's meta.ts (import.meta.glob) -->
            <a href={domain.href}
              class="place"
              aria-current={current?.folder === domain.folder ? "page" : undefined}
              aria-label={count > 0 ? nav.count.read(domain.label, count) : undefined}
              onclick={followed}
            >
              {@render icon(domain.icon, "row-icon")}
              <span class="place-label">{domain.label}</span>
              {#if count > 0}<span class="tally" aria-hidden="true">{nav.count.shown(count)}</span>{/if}
            </a>
            {#if domain.tabs.length > 0}
              <ul class="subs">
                {#each domain.tabs as tab (tab.folder)}
                  <li>
                    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own route, from a domain's meta.ts (import.meta.glob) -->
                    <a class="sub" href={tab.href} aria-current={path === tab.href ? "page" : undefined} onclick={followed}>{tab.label}</a>
                  </li>
                {/each}
              </ul>
            {/if}
          </li>
        {/each}
      </ul>
    </section>
    {#if own.length > 0}
      <section class="group" aria-labelledby="{id}-you">
        <h3 class="group-title" id="{id}-you">{session?.signed_in ? (session.name ?? nav.you) : nav.you}</h3>
        <ul class="rows">
          {#each own as place (place.key)}
            <li>{@render row(place)}</li>
          {/each}
        </ul>
      </section>
    {/if}
  {/if}
</Sheet>

<style>
  /* A column beside the page on a computer. */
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

  /* The tab bar: only on a phone, fixed at the foot of the screen above the phone's home bar. */
  .bar {
    position: fixed;
    inset-inline: 0;
    inset-block-end: 0;
    z-index: var(--cl-layer-overlay);
    display: none;
    padding-inline: var(--cl-space-3xs);
    padding-block-end: env(safe-area-inset-bottom);
    border-block-start: var(--cl-line-thin) solid var(--cl-color-border-default);
    background: var(--cl-color-bg-surface);
  }

  /* Each tab is an equal share of the bar, at least 48 dp: its icon in a pill (the surface, which
     sinks under a finger and carries the wave) and its name under it. */
  .item {
    position: relative;
    display: grid;
    flex: 1 1 0;
    justify-items: center;
    min-inline-size: 0;
    min-block-size: var(--cl-size-target);
    padding-block: var(--cl-space-3xs);
    padding-inline: 0;
    border: none;
    background: none;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
    text-decoration: none;
    cursor: pointer;
  }

  .pill {
    position: absolute;
    inset-block-start: var(--cl-space-3xs);
    inset-inline: 0;
    inline-size: var(--cl-space-xl);
    block-size: var(--cl-space-l);
    margin-inline: auto;
    overflow: hidden;
    border-radius: var(--cl-radius-pill);
    background: var(--fill, var(--cl-color-none));
    transition: background-color var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .wave {
    position: absolute;
    border-radius: var(--cl-radius-pill);
    background: var(--cl-color-effect-wave);
    opacity: 0;
    pointer-events: none;
  }

  .face {
    position: relative;
    display: grid;
    justify-items: center;
    gap: var(--cl-space-3xs);
    max-inline-size: 100%;
  }

  .glyph {
    position: relative;
    display: grid;
    place-items: center;
    block-size: var(--cl-space-l);
  }

  .glyph-icon {
    inline-size: var(--cl-size-icon);
    block-size: var(--cl-size-icon);
  }

  /* A count over the icon's corner: the accent's fill, its number in words for screen readers in
     the tab's name. */
  .count,
  .tally {
    min-inline-size: var(--cl-space-s);
    padding-inline: var(--cl-space-3xs);
    border-radius: var(--cl-radius-pill);
    background: var(--cl-color-accent-fill);
    color: var(--cl-color-accent-on-fill);
    font: var(--cl-type-small);
    font-size: var(--cl-step--2);
    line-height: var(--cl-leading-tight);
    text-align: center;
  }

  .count {
    position: absolute;
    inset-block-start: 0;
    inset-inline-start: 60%;
  }

  .name {
    max-inline-size: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .item:hover {
    --fill: var(--cl-color-bg-soft);

    color: var(--cl-color-fg-default);
  }

  /* The current tab, or More when the page is one of the places under it. */
  .item[aria-current="page"],
  .item[data-here] {
    --fill: var(--cl-color-accent-subtle);

    color: var(--cl-color-accent-fg);
    font-weight: var(--cl-weight-medium);
  }

  /* The Go-to sheet: its search, every place as a tile with its tabs under it, then the person's. */
  .find {
    margin: 0;
  }

  .group {
    display: grid;
    gap: var(--cl-space-2xs);
  }

  .group-title {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .places,
  .subs,
  .rows {
    display: grid;
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .places {
    grid-template-columns: repeat(auto-fill, minmax(16ch, 1fr));
    gap: var(--cl-space-2xs);
  }

  .rows {
    gap: var(--cl-space-3xs);
  }

  .subs {
    padding-inline-start: var(--cl-space-s);
  }

  .place,
  .row {
    display: flex;
    gap: var(--cl-space-xs);
    align-items: center;
    box-sizing: border-box;
    inline-size: 100%;
    min-block-size: var(--cl-size-target);
    padding-inline: var(--cl-space-xs);
    border: var(--cl-line-thin) solid var(--cl-color-none);
    border-radius: var(--cl-radius-m);
    background: none;
    color: var(--cl-color-fg-default);
    font: var(--cl-type-label);
    text-align: start;
    text-decoration: none;
    cursor: pointer;
  }

  .place {
    border-color: var(--cl-color-border-default);
    background: var(--cl-color-bg-soft);
  }

  .place-label {
    flex: 1 1 auto;
    min-inline-size: 0;
  }

  .place:hover,
  .row:hover {
    background: var(--cl-color-bg-soft);
    border-color: var(--cl-color-border-default);
  }

  .place[aria-current="page"],
  .row[aria-current="page"] {
    border-color: var(--cl-color-accent-fg);
    background: var(--cl-color-accent-subtle);
  }

  .row-icon {
    flex: none;
    inline-size: var(--cl-size-icon);
    block-size: var(--cl-size-icon);
  }

  .row-words {
    display: grid;
  }

  .row-detail {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .sub {
    display: flex;
    align-items: center;
    min-block-size: var(--cl-size-target);
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-small);
  }

  .sub[aria-current="page"] {
    font-weight: var(--cl-weight-medium);
  }

  .out {
    margin: 0;
  }

  .none {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  /* On a phone: a slim bar over the page (the brand, the avatar, and the current domain's tabs in a
     row that scrolls sideways), and the tab bar at the foot; the domains are there, not here. The
     layout keeps the page's foot clear of the tab bar at the same width. */
  @media (width <= 80ch) {
    .shell {
      position: static;
      flex: 1 1 100%;
      flex-flow: row wrap;
      align-items: center;
      max-inline-size: none;
      padding: var(--cl-space-2xs) var(--cl-space-s);
      border-inline-end: none;
      border-block-end: var(--cl-line-thin) solid var(--cl-color-border-default);
    }

    .domains {
      display: none;
    }

    .who {
      margin-block-start: 0;
      margin-inline-start: auto;
    }

    .tabs {
      flex: 1 1 100%;
      flex-wrap: nowrap;
      order: 1;
      overflow-x: auto;
      padding-inline-start: 0;
      scrollbar-width: none;
    }

    .tab {
      flex: none;
      padding-inline: var(--cl-space-s);
    }

    .bar {
      display: flex;
    }
  }
</style>
