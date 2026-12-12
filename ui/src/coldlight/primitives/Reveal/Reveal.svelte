<!-- Reveal: its content rises into place the first time it scrolls into view, a step after the one before it (motion's inView and animate); still under reduced motion. Its variants are in Reveal.variants.ts. -->
<script lang="ts">
  import { animate, inView } from "motion";
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";
  import { meta, type RevealFrom } from "./Reveal.variants.ts";

  interface Props extends HTMLAttributes<HTMLDivElement> {
    children: Snippet;
    step?: number;
    from?: RevealFrom;
  }

  let { children, step = 0, from = meta.variants.from.default, ...rest }: Props = $props();

  let element: HTMLDivElement | undefined = $state();
  const offsets: Record<RevealFrom, string> = { below: "translateY(0.75rem)", left: "translateX(-0.75rem)", none: "none" };

  $effect(() => {
    if (!element || typeof IntersectionObserver === "undefined") return;
    if (typeof window.matchMedia === "function" && window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const target = element;
    target.style.opacity = "0";
    return inView(
      target,
      () => {
        animate(target, { opacity: [0, 1], transform: [offsets[from], "none"] }, { duration: 0.42, delay: step * 0.06, ease: [0.2, 0, 0, 1] });
      },
      { amount: 0.1 },
    );
  });
</script>

<div {...rest} class="reveal" data-from={from} bind:this={element}>
  {@render children()}
</div>

<style>
  .reveal {
    min-inline-size: 0;
  }

  .reveal[data-from="below"],
  .reveal[data-from="left"],
  .reveal[data-from="none"] {
    will-change: opacity, transform;
  }
</style>
