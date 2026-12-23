<script lang="ts">
  import "#coldlight/tokens/build/tokens.css";
  import "#coldlight/base.css";
  import { onMount } from "svelte";
  import { applyTier } from "#coldlight/effects/tier.ts";
  import UpdateReady from "./UpdateReady.svelte";
  import { start } from "./worker.svelte.ts";

  let { children } = $props();

  // The effects tier (ADR 0015): lite where the browser asks to save data or has little memory.
  // The person's own choice in Settings is not built yet; until it is, this is the default for the device.
  if (typeof document !== "undefined") applyTier(document.documentElement);

  // The app's one service worker: offline, pushes, and new versions (mobile-experience O1).
  onMount(() => void start());
</script>

{@render children()}
<UpdateReady />
