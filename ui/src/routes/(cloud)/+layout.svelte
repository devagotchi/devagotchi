<!-- Cloud Admin's shell: running the service, apart from the person's own dashboard, rendered from the one answer (ADR 0027 point 2, the root layout's). A top bar with its name and the person's menu (back to their dashboard); the section rail built from the section folders' meta.ts, showing only the pages the answer opens (each page's permission held, its flag on); and the page, whose header shows its section's pages as tabs (page-nav.ts gives them, only those the person may open). Someone signed out is asked to sign in; someone not on staff, or whose role does not open this page, is told so; the engine refuses their calls either way. -->
<script lang="ts">
  import { page } from "$app/state";
  import { access } from "../access.svelte.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import UserMenu from "#coldlight/patterns/UserMenu/UserMenu.svelte";
  import { givePageNav } from "../page-nav.ts";
  import CloudNav from "./CloudNav.svelte";
  import { cloud } from "./cloud.ts";
  import { navAt, opens, sectionsFor } from "./section.ts";
  import { sections } from "./sections.ts";

  let { children } = $props();
  const answer = access();
  const session = $derived(answer?.answer);
  const failed = $derived(answer?.failed ?? false);

  const path = $derived(page.url.pathname.replace(/\/$/, ""));
  const visible = $derived(sectionsFor(sections, session));
  const allowed = $derived(opens(sections, path, session));
  const signIn = $derived(`${cloud.paths.signIn}?return_to=${encodeURIComponent(page.url.pathname + page.url.search)}`);

  givePageNav(() => navAt(visible, path));

  // The profile gate (ADR 0020): staff finish their own account first, as everyone does.
  $effect(() => {
    if (session?.needs_profile) window.location.assign("/welcome");
  });

  function load() {
    void answer?.load();
  }
</script>

<div class="cloud">
  <header class="bar">
    <p class="brand"><span class="dot" aria-hidden="true"></span>{cloud.title}</p>
    {#if session?.signed_in}
      <UserMenu
        name={session.name ?? cloud.you}
        role={cloud.role(session.operator)}
        label={cloud.yourMenu}
        closeLabel={cloud.close}
        view="admin"
        here={cloud.here}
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
        <CloudNav sections={visible} {path} />
      </aside>
    {/if}
    <main class="main">
      {#if failed}
        <div class="gate">
          <Notice tone="warning" title={cloud.checkFailed.title}>
            <Button onclick={load}>{cloud.checkFailed.retry}</Button>
          </Notice>
        </div>
      {:else if !session}
        <p class="gate" role="status">{cloud.checking}</p>
      {:else if !session.signed_in}
        <div class="gate">
          <Notice title={cloud.signInFirst.title}>
            {cloud.signInFirst.body}
            {#snippet next()}<a href={signIn} rel="external">{cloud.signInFirst.action}</a>{/snippet}
          </Notice>
        </div>
      {:else if !session.staff}
        <div class="gate"><Notice tone="warning" title={cloud.staffOnly.title}>{cloud.staffOnly.body}</Notice></div>
      {:else if !allowed}
        <div class="gate"><Notice title={cloud.needsAccess.title}>{cloud.needsAccess.body}</Notice></div>
      {:else}
        {@render children()}
      {/if}
    </main>
  </div>
</div>

<style>
  /* One column that never grows past the screen: the rail's row and the page's tabs scroll inside
     themselves instead. At least the window's height, so the rail beside a short page still runs
     to the window's foot. */
  .cloud {
    display: grid;
    grid-template-rows: auto 1fr;
    grid-template-columns: minmax(0, 1fr);
    min-block-size: var(--cl-size-screen);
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
    align-items: center;
    gap: var(--cl-space-xs);
    margin: 0;
    font: var(--cl-type-title);
    text-shadow: 0 var(--cl-line-thick) 0 var(--cl-color-effect-text-depth);
  }

  .dot {
    inline-size: var(--cl-space-s);
    block-size: var(--cl-space-s);
    border-radius: var(--cl-radius-pill);
    background: var(--cl-color-effect-glow);
    box-shadow: var(--cl-elevation-rest);
  }

  /* The rail beside the page, or a row above it when the screen is too narrow for both (the rail's
     own CSS turns it into a row at the same width). */
  .body {
    display: flex;
    flex-wrap: wrap;
    align-items: stretch;
  }

  .side {
    flex: 0 0 auto;
    min-inline-size: 22ch;
    padding: var(--cl-space-s) var(--cl-space-xs);
    border-inline-end: var(--cl-line-thin) solid var(--cl-color-border-default);
    background: var(--cl-color-bg-surface);
  }

  .main {
    flex: 1 1 0;
    min-inline-size: 0;
  }

  .gate {
    margin: 0;
    padding: var(--cl-space-m) var(--cl-space-s);
  }

  @media (width <= 88ch) {
    .body {
      flex-flow: column nowrap;
    }

    .side {
      min-inline-size: 0;
      padding: var(--cl-space-3xs) var(--cl-space-xs) 0;
      border-inline-end: none;
      border-block-end: var(--cl-line-thin) solid var(--cl-color-border-default);
    }
  }
</style>
