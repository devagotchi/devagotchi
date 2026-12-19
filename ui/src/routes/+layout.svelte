<script lang="ts">
  import "#coldlight/tokens/build/tokens.css";
  import "#coldlight/base.css";
  import { onMount } from "svelte";
  import UpdateReady from "./UpdateReady.svelte";
  import { start } from "./worker.svelte.ts";

  let { children } = $props();

  // The app's one service worker: offline, pushes, and new versions (mobile-experience O1).
  onMount(() => void start());
</script>

{@render children()}
<UpdateReady />
