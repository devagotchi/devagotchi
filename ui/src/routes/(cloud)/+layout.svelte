<!-- Cloud Admin's shell: running the service, apart from the person's own dashboard. A top bar with its name and the person's menu (back to their dashboard), the left menu built from the section folders' meta.ts, and the page. Only the hub's staff are shown it; the engine refuses everyone else's calls either way. -->
<script lang="ts">
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { call } from "../../api/call.ts";
  import { identitySessionGet, type SessionAnswer } from "../../api/generated/identity.ts";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import UserMenu from "#coldlight/patterns/UserMenu/UserMenu.svelte";
  import CloudNav from "./CloudNav.svelte";
  import { cloud } from "./cloud.ts";
  import { sections } from "./sections.ts";

  let { children } = $props();
  let session = $state<SessionAnswer | undefined>();

  onMount(() => {
    call(identitySessionGet, undefined)
      .then((answer) => (session = answer))
      .catch(() => {});
  });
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
    <aside class="side">
      <CloudNav {sections} path={page.url.pathname} />
    </aside>
    <main class="main">
    {#if session && !session.staff}
      <Notice tone="warning" title={cloud.staffOnly.title}>{cloud.staffOnly.body}</Notice>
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
    border-block-end: var(--cl-line-thin) solid var(--cl-color-border);
    background: var(--cl-color-surface);
    box-shadow: var(--cl-elevation-raised);
  }

  .brand {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    gap: var(--cl-space-xs);
    margin: 0;
    font: var(--cl-type-title);
    text-shadow: 0 var(--cl-line-thick) 0 var(--cl-color-text-depth);
  }

  .dot {
    inline-size: var(--cl-space-s);
    block-size: var(--cl-space-s);
    align-self: center;
    border-radius: var(--cl-radius-pill);
    background: var(--cl-color-glow);
    box-shadow: var(--cl-elevation-rest);
  }

  .intro {
    color: var(--cl-color-text-muted);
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
    border-inline-end: var(--cl-line-thin) solid var(--cl-color-border);
    background: var(--cl-color-surface);
  }

  .main {
    flex: 999 1 0;
    min-inline-size: 60%;
  }
</style>
