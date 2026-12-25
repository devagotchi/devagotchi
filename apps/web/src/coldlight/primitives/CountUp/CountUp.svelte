<!-- CountUp: a number that counts up to its value when it appears, and to each new value after; still under reduced motion. Its variants are in CountUp.variants.ts. -->
<script lang="ts">
  import { cubicOut } from "svelte/easing";
  import { Tween } from "svelte/motion";
  import type { HTMLAttributes } from "svelte/elements";
  import { meta, type CountUpSize } from "./CountUp.variants.ts";

  interface Props extends Omit<HTMLAttributes<HTMLSpanElement>, "children"> {
    value: number;
    suffix?: string;
    size?: CountUpSize;
  }

  let { value, suffix = "", size = meta.variants.size.default, ...rest }: Props = $props();

  const still = typeof window !== "undefined" && typeof window.matchMedia === "function" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
  const shown = new Tween(0, { duration: still ? 0 : 700, easing: cubicOut });
  $effect(() => {
    shown.target = value;
  });
  const text = $derived(`${Math.round(shown.current).toLocaleString("en")}${suffix}`);
</script>

<span {...rest} class="count" data-size={size}>{text}</span>

<style>
  .count {
    font-variant-numeric: tabular-nums;
    font-weight: var(--cl-weight-bold);
  }

  .count[data-size="inline"] {
    font: inherit;
    font-variant-numeric: tabular-nums;
  }

  .count[data-size="figure"] {
    font: var(--cl-type-title);
    font-weight: var(--cl-weight-bold);
  }

  .count[data-size="hero"] {
    font: var(--cl-type-heading);
    font-weight: var(--cl-weight-bold);
  }
</style>
