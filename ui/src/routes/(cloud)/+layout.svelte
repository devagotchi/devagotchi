<!-- Cloud Admin's shell: running the service, apart from the person's own dashboard. A top bar with its name and the person's menu (back to their dashboard), the left menu built from the section folders' meta.ts showing only the pages the person's permissions open, and the page. Someone signed out is asked to sign in; someone not on staff, or whose role does not open this page, is told so; the engine refuses their calls either way. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { afterNavigate } from "$app/navigation";
  import { call } from "../../api/call.ts";
  import { identitySessionGet, type SessionAnswer } from "../../api/generated/identity.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import UserMenu from "#coldlight/patterns/UserMenu/UserMenu.svelte";
  import CloudNav from "./CloudNav.svelte";
  import { cloud } from "./cloud.ts";
  import { opens, sectionsFor } from "./section.ts";
  import { sections } from "./sections.ts";

  let { children } = $props();
  let session = $state<SessionAnswer | undefined>();
  let failed = $state(false);
  let menuOpen = $state(false);

  const path = $derived(page.url.pathname.replace(/\/$/, ""));
  const visible = $derived(sectionsFor(sections, session));
  const allowed = $derived(opens(sections, path, session));
  const signIn = $derived(`${cloud.paths.signIn}?return_to=${encodeURIComponent(page.url.pathname + page.url.search)}`);

  async function load() {
    failed = false;
    try {
      session = await call(identitySessionGet, undefined);
    } catch {
      failed = true;
    }
  }
  afterNavigate(() => (menuOpen = false));
  onMount(() => void load());
</script>

<div class="cloud">
  <header class="bar">
    <p class="brand"><span class="dot" aria-hidden="true"></span>{cloud.title}<span class="intro">{cloud.intro}</span></p>
    {#if session?.signed_in}
      <UserMenu
        name={session.name ?? cloud.you}
        role={cloud.role(session.operator)}
        label={cloud.yourMenu}
        closeLabel={cloud.close}
        view="admin"
        items={[
          { label: cloud.back.label, detail: cloud.back.detail, href: cloud.paths.home, switch: true },
          { label: cloud.account, href: cloud.paths.account },
        ]}
        signOut={{ label: cloud.signOut, action: cloud.paths.signOut }}
      />
    {/if}
  </header>
  <div class="body">
    {#if session?.staff}
      <aside class="side">
        <div class="toggle"><Button aria-controls="cloud-sections" aria-expanded={menuOpen} onclick={() => (menuOpen = !menuOpen)}>{cloud.sectionsMenu}</Button></div>
        <div class="sections" class:open={menuOpen} id="cloud-sections"><CloudNav sections={visible} path={page.url.pathname} /></div>
      </aside>
    {/if}
    <main class="main">
    {#if failed}
      <Notice tone="warning" title={cloud.checkFailed.title}>
        <Button onclick={load}>{cloud.checkFailed.retry}</Button>
      </Notice>
    {:else if !session}
      <p role="status">{cloud.checking}</p>
    {:else if !session.signed_in}
      <Notice title={cloud.signInFirst.title}>
        {cloud.signInFirst.body}
        {#snippet next()}<a href={signIn} rel="external">{cloud.signInFirst.action}</a>{/snippet}
      </Notice>
    {:else if !session.staff}
      <Notice tone="warning" title={cloud.staffOnly.title}>{cloud.staffOnly.body}</Notice>
    {:else if !allowed}
      <Notice title={cloud.needsAccess.title}>{cloud.needsAccess.body}</Notice>
    {:else}
      {@render children()}
    {/if}
    </main>
  </div>
</div>

<style>
  .cloud {
    display: grid;
    grid-template-rows: auto 1fr;
  }

  .bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--cl-space-s);
    padding: var(--cl-space-xs) var(--cl-space-s);
    border-block-end: var(--cl-line-thin) solid var(--cl-color-border-default);
    background: var(--cl-color-bg-surface);
    box-shadow: var(--cl-elevation-raised);
  }

  .brand {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--cl-space-xs);
    margin: 0;
    font: var(--cl-type-title);
    text-shadow: 0 var(--cl-line-thick) 0 var(--cl-color-effect-text-depth);
  }

  .dot {
    inline-size: var(--cl-space-s);
    block-size: var(--cl-space-s);
    align-self: center;
    border-radius: var(--cl-radius-pill);
    background: var(--cl-color-effect-glow);
    box-shadow: var(--cl-elevation-rest);
  }

  .intro {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
    text-shadow: none;
  }

  /* The menu beside the page, or above it when the screen is too narrow for both (no breakpoint:
     the page needs at least 60% of the width, so on a phone the menu wraps above it). */
  .body {
    display: flex;
    flex-wrap: wrap;
  }

  .side {
    flex: 1 1 24ch;
    padding: var(--cl-space-s);
    border-inline-end: var(--cl-line-thin) solid var(--cl-color-border-default);
    background: var(--cl-color-bg-surface);
  }

  .main {
    flex: 999 1 0;
    min-inline-size: 60%;
  }

  .toggle {
    display: none;
  }

  /* On a phone the sections sit above the page, closed until their button opens them. */
  @media (width <= 88ch) {
    .toggle {
      display: block;
    }

    .sections:not(.open) {
      display: none;
    }
  }
</style>
