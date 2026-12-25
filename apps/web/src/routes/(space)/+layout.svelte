<!-- The app's pages: the navigation built from the domains' meta.ts (ui.md U3) with the one answer (ADR 0027 point 2: who is signed in, what they may do, what is on for them; a domain or a page whose needs it does not allow is neither in the navigation nor shown) (a side menu on a computer; on a phone a tab bar at the foot, the Go-to sheet and swipes between the tabs, which move this page), each page with its domain's tabs in its own header (page-nav.ts), the page's own errors kept in the browser's buffer, and while the person has dev stats on, the dev stats drawer at their foot (D4). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { call } from "../../api/call.ts";
  import { remember } from "../../api/buffer.ts";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import { access } from "../access.svelte.ts";
  import AppNav from "./AppNav.svelte";
  import type { DomainMeta } from "./domain.ts";
  import { WELCOME, domainsOf, gated, nav, navOf, opensIn, shownTo } from "./shell.ts";
  import { givePageNav } from "../page-nav.ts";
  import type { CallSummary, DevStats } from "../../api/generated/ops.ts";
  import { opsDevStatsGet, opsTokensGet } from "../../api/generated/ops.ts";
  import DevStatsDrawer from "./ops/calls/DevStatsDrawer.svelte";

  let { children } = $props();
  let drawer = $state<{ stats: DevStats; calls: CallSummary[] } | undefined>();
  const answer = access();
  const session = $derived(answer?.answer);
  /** The page, which a swipe on a phone moves to the next or previous tab. */
  let area = $state<HTMLElement | undefined>();

  const domains = domainsOf(import.meta.glob<{ meta: DomainMeta }>("./*/meta.ts", { eager: true }));
  // Each page's header shows its domain's tabs: only the domains this person may see give any.
  const path = $derived(page.url.pathname.replace(/\/$/, ""));
  givePageNav(() => navOf(shownTo(domains, session), path));
  // A page whose needs the answer does not allow is not shown (its domain is not in the menu).
  const opens = $derived(session === undefined || opensIn(domains, path, session));

  // The profile gate (ADR 0020): an account that lacks what every account says finishes it first.
  $effect(() => {
    if (session && gated(session, window.location.pathname)) window.location.assign(WELCOME);
  });

  onMount(() => {
    const failed = (event: ErrorEvent) => remember({ kind: "error", message: event.message });
    const rejected = (event: PromiseRejectionEvent) => remember({ kind: "rejection", message: String(event.reason) });
    window.addEventListener("error", failed);
    window.addEventListener("unhandledrejection", rejected);
    // The drawer is extra: a person signed out, or a hub without browser sign-in, has none,
    // and the refusal is already in the buffer `call` keeps.
    call(opsDevStatsGet, undefined)
      .then(async (stats) => {
        if (stats.on) drawer = { stats, calls: (await call(opsTokensGet, { hours: 1 })).recent };
      })
      .catch(() => {});
    return () => {
      window.removeEventListener("error", failed);
      window.removeEventListener("unhandledrejection", rejected);
    };
  });
</script>

<div class="app" data-backdrop="wash">
  <AppNav {domains} {session} path={page.url.pathname} page={area} />
  <main class="page" bind:this={area}>
    {#if opens}
      {@render children()}
    {:else}
      <div class="closed"><Notice title={nav.closed.title}>{nav.closed.body}</Notice></div>
    {/if}
  </main>
</div>
{#if drawer}<DevStatsDrawer stats={drawer.stats} calls={drawer.calls} />{/if}

<style>
  /* The side menu beside the page on a computer, above it on a phone, both on the spring wash
     (ui.md U17), the wash backdrop recipe (data-backdrop): CSS gradients, nothing downloaded. */
  .app {
    display: flex;
    flex-wrap: wrap;
  }

  .page {
    flex: 999 1 60ch;
    min-inline-size: 0;
  }

  .closed {
    padding: var(--cl-space-m) var(--cl-space-s);
  }

  /* On a phone (shell.ts PHONE) the tab bar is fixed at the screen's foot: the page's foot stays
     clear of it (a 48 dp tab and its spacing) and of the phone's home bar. */
  @media (width <= 80ch) {
    .page {
      padding-block-end: calc(var(--cl-size-target) + var(--cl-space-m) + env(safe-area-inset-bottom));
    }
  }
</style>
