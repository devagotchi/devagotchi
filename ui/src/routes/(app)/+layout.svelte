<!-- The app's pages: the navigation built from the domains' meta.ts (ui.md U3) with who is signed in, each page, the page's own errors kept in the browser's buffer, and while the person has dev stats on, the dev stats drawer at their foot (D4). -->
<script lang="ts">
  import { onMount } from "svelte";
  import { page } from "$app/state";
  import { call } from "../../api/call.ts";
  import { remember } from "../../api/buffer.ts";
  import { identitySessionGet, type SessionAnswer } from "../../api/generated/identity.ts";
  import AppNav from "./AppNav.svelte";
  import type { DomainMeta } from "./domain.ts";
  import { domainsOf } from "./shell.ts";
  import type { CallSummary, DevStats } from "../../api/generated/ops.ts";
  import { opsDevStatsGet, opsTokensGet } from "../../api/generated/ops.ts";
  import DevStatsDrawer from "./ops/calls/DevStatsDrawer.svelte";

  let { children } = $props();
  let drawer = $state<{ stats: DevStats; calls: CallSummary[] } | undefined>();
  let session = $state<SessionAnswer | undefined>();

  const domains = domainsOf(import.meta.glob<{ meta: DomainMeta }>("./*/meta.ts", { eager: true }));

  onMount(() => {
    const failed = (event: ErrorEvent) => remember({ kind: "error", message: event.message });
    const rejected = (event: PromiseRejectionEvent) => remember({ kind: "rejection", message: String(event.reason) });
    window.addEventListener("error", failed);
    window.addEventListener("unhandledrejection", rejected);
    // Who is signed in, and so which domains the navigation shows (the staff's only to them).
    call(identitySessionGet, undefined)
      .then((answer) => (session = answer))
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

<AppNav {domains} {session} path={page.url.pathname} />
{@render children()}
{#if drawer}<DevStatsDrawer stats={drawer.stats} calls={drawer.calls} />{/if}
