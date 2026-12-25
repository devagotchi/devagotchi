<!-- UpdateReady: a new version of the app is installed and waits until the person reloads (mobile-experience O1). -->
<script lang="ts">
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import { update, worker } from "./worker.svelte.ts";
</script>

{#if worker.waiting}
  <div class="ready">
    <Notice tone="info" title="A new version is ready" live>
      It takes over when you reload; what you are doing stays as it is until then.
      {#snippet next()}
        <Button tone="accent" emphasis="solid" onclick={update}>Reload</Button>
      {/snippet}
    </Notice>
  </div>
{/if}

<style>
  /* It floats over the page, so it is glass, below the phone's own top edge. */
  .ready {
    position: fixed;
    inset-block-start: calc(env(safe-area-inset-top) + var(--cl-space-s));
    inset-inline: var(--cl-space-s);
    z-index: var(--cl-layer-overlay);
    max-inline-size: var(--cl-size-dialog);
    margin-inline: auto;
    background: var(--cl-color-bg-glass);
    border: var(--cl-line-thin) solid var(--cl-color-border-glass);
    border-radius: var(--cl-radius-m);
  }
</style>
