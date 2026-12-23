<script lang="ts">
  import "#coldlight/tokens/build/tokens.css";
  import "#coldlight/base.css";
  import { onMount } from "svelte";
  import { applyTier } from "#coldlight/effects/tier.ts";
  import { Access, giveAccess } from "./access.svelte.ts";
  import UpdateReady from "./UpdateReady.svelte";
  import { start } from "./worker.svelte.ts";

  let { children } = $props();

  // The one answer (ADR 0027 point 2): read here once, given to both shells and every page, read
  // again when the account's stream says access changed. Nothing else asks who the browser is.
  const access = new Access();
  giveAccess(access);

  // The effects tier (ADR 0015): lite where the browser asks to save data or has little memory.
  // The person's own choice in Settings is not built yet; until it is, this is the default for the device.
  if (typeof document !== "undefined") applyTier(document.documentElement);

  // The app's one service worker: offline, pushes, and new versions (mobile-experience O1).
  onMount(() => {
    void start();
    void access.load();
    return () => access.end();
  });
</script>

{@render children()}
<UpdateReady />
