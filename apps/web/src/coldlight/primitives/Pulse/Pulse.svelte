<!-- Pulse: a small dot that breathes, beside words that say what is live: online, listening, running. Still under reduced motion. Its variants are in Pulse.variants.ts. -->
<script lang="ts">
  import type { HTMLAttributes } from "svelte/elements";
  import { meta, type PulseTone } from "./Pulse.variants.ts";

  interface Props extends Omit<HTMLAttributes<HTMLSpanElement>, "children"> {
    label: string;
    tone?: PulseTone;
  }

  let { label, tone = meta.variants.tone.default, ...rest }: Props = $props();
</script>

<span {...rest} class="pulse" data-tone={tone}><span class="dot" aria-hidden="true"></span>{label}</span>

<style>
  .pulse {
    display: inline-flex;
    gap: var(--cl-space-2xs);
    align-items: center;
    font: var(--cl-type-label);
  }

  .dot {
    inline-size: var(--cl-space-xs);
    block-size: var(--cl-space-xs);
    border-radius: var(--cl-radius-pill);
    background: var(--dot);
    animation: breathe calc(var(--cl-duration-normal) * 7) var(--cl-easing-standard) infinite alternate;
  }

  .pulse[data-tone="live"] {
    --dot: var(--cl-color-effect-spark);
  }

  .pulse[data-tone="accent"] {
    --dot: var(--cl-color-accent-fg);
  }

  .pulse[data-tone="pending"] {
    --dot: var(--cl-color-effect-glow);
  }

  .pulse[data-tone="danger"] {
    --dot: var(--cl-color-danger-fg);
  }

  @keyframes breathe {
    to {
      opacity: var(--cl-opacity-disabled);
    }
  }
</style>
