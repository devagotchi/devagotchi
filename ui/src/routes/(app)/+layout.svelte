<!-- The app's pages: the navigation built from the domains' meta.ts (ui.md U3) with who is signed in (a side menu on a computer; on a phone a tab bar at the foot, the Go-to sheet and swipes between the tabs, which move this page), each page with its domain's tabs in its own header (page-nav.ts), the page's own errors kept in the browser's buffer, and while the person has dev stats on, the dev stats drawer at their foot (D4). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { call } from "../../api/call.ts";
  import { remember } from "../../api/buffer.ts";
  import { identitySessionGet, type SessionAnswer } from "../../api/generated/identity.ts";
  import AppNav from "./AppNav.svelte";
  import type { DomainMeta } from "./domain.ts";
  import { WELCOME, domainsOf, gated, navOf, shownTo } from "./shell.ts";
  import { givePageNav } from "../page-nav.ts";
  import type { CallSummary, DevStats } from "../../api/generated/ops.ts";
  import { opsDevStatsGet, opsTokensGet } from "../../api/generated/ops.ts";
  import DevStatsDrawer from "./ops/calls/DevStatsDrawer.svelte";

  let { children } = $props();
  let drawer = $state<{ stats: DevStats; calls: CallSummary[] } | undefined>();
  let session = $state<SessionAnswer | undefined>();
  /** The page, which a swipe on a phone moves to the next or previous tab. */
  let area = $state<HTMLElement | undefined>();

  const domains = domainsOf(import.meta.glob<{ meta: DomainMeta }>("./*/meta.ts", { eager: true }));
  // Each page's header shows its domain's tabs: only the domains this person may see give any.
  givePageNav(() => navOf(shownTo(domains, session), page.url.pathname.replace(/\/$/, "")));

  onMount(() => {
    const failed = (event: ErrorEvent) => remember({ kind: "error", message: event.message });
    const rejected = (event: PromiseRejectionEvent) => remember({ kind: "rejection", message: String(event.reason) });
    window.addEventListener("error", failed);
    window.addEventListener("unhandledrejection", rejected);
    // Who is signed in, and so which domains the navigation shows (the staff's only to them).
    call(identitySessionGet, undefined)
      .then((answer) => {
        session = answer;
        // The profile gate (ADR 0020): an account that lacks what every account says finishes it first.
        if (gated(answer, window.location.pathname)) window.location.assign(WELCOME);
      })
      .catch(() => {});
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

<div class="app">
  <AppNav {domains} {session} path={page.url.pathname} page={area} />
  <main class="page" bind:this={area}>
    {@render children()}
  </main>
</div>
{#if drawer}<DevStatsDrawer stats={drawer.stats} calls={drawer.calls} />{/if}

<style>
  /* The side menu beside the page on a computer, above it on a phone, both on the spring wash
     (ui.md U17): a CSS gradient, nothing downloaded. */
  .app {
    display: flex;
    flex-wrap: wrap;
    background-color: var(--cl-color-bg-page);
    background-image:
      radial-gradient(60% 46% at 0% 0%, var(--cl-color-effect-wash-spring), transparent),
      radial-gradient(46% 40% at 100% 0%, var(--cl-color-effect-wash-mint), transparent),
      radial-gradient(52% 44% at 78% 100%, var(--cl-color-effect-wash-lime), transparent);
    background-attachment: fixed;
  }

  .page {
    flex: 999 1 60ch;
    min-inline-size: 0;
  }

  /* On a phone (shell.ts PHONE) the tab bar is fixed at the screen's foot: the page's foot stays
     clear of it (a 48 dp tab and its spacing) and of the phone's home bar. */
  @media (width <= 80ch) {
    .page {
      padding-block-end: calc(var(--cl-size-target) + var(--cl-space-m) + env(safe-area-inset-bottom));
    }
  }
</style>
