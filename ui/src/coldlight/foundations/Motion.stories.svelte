<script module lang="ts">
  import { defineMeta } from "@storybook/addon-svelte-csf";
  import { springs } from "../tokens/build/springs.ts";

  // Motion (ADR 0015 point 4): each role's spring, written once as a token and drawn here from the
  // CSS easing the build samples from it (`--cl-spring-<role>`), the same spring Motion runs for a
  // gesture; a ball moved by each; and the ambient loops, which play only at the full effects tier
  // (a section asks for it with data-fx="full") and never under reduced motion.
  const { Story } = defineMeta({
    title: "Foundations/Motion",
    parameters: { layout: "fullscreen", docs: { description: { component: "The springs as CSS easings, and the ambient loops at the full tier." } } },
  });

  const roles = Object.keys(springs) as Array<keyof typeof springs>;
  const loops = [
    ["breathe", "Breathe: alive and waiting"],
    ["glow-pulse", "Glow pulse: a halo swelling"],
    ["shimmer", "Shimmer: light passing across"],
    ["drift", "Drift: floating"],
  ] as const;
</script>

<script lang="ts">
  import { onMount } from "svelte";

  /** Each spring's curve, read from its CSS easing token, as points of an SVG polyline. */
  let curves = $state<Record<string, string>>({});
  let moved = $state<Record<string, boolean>>({});

  onMount(() => {
    const style = getComputedStyle(document.documentElement);
    const out: Record<string, string> = {};
    for (const role of roles) {
      const values = (/linear\(([^)]*)\)/.exec(style.getPropertyValue(`--cl-spring-${role}`))?.[1] ?? "")
        .split(",")
        .map(Number)
        .filter((n) => Number.isFinite(n));
      out[role] = values.map((v, i) => `${((i / Math.max(1, values.length - 1)) * 100).toFixed(1)},${(60 - v * 44).toFixed(1)}`).join(" ");
    }
    curves = out;
  });
</script>

<Story name="Springs" asChild>
  <section class="band" aria-label="Springs">
    {#each roles as role (role)}
      <div class="spring">
        <div class="about">
          <strong>{role}</strong>
          <span class="line">{springs[role].visualDuration * 1000} ms to look done, bounce {springs[role].bounce}</span>
        </div>
        <svg class="curve" viewBox="0 0 100 64" aria-hidden="true" preserveAspectRatio="none">
          <line class="target" x1="0" x2="100" y1="16" y2="16"></line>
          <polyline class="path" points={curves[role] ?? ""}></polyline>
        </svg>
        <div class="track">
          <span class="ball" data-spring={role} data-moved={moved[role] ? "" : undefined}></span>
        </div>
        <button class="go" type="button" aria-pressed={moved[role] ?? false} onclick={() => (moved = { ...moved, [role]: !moved[role] })}>Move with {role}</button>
      </div>
    {/each}
  </section>
</Story>

<Story name="Ambient loops at the full tier" asChild>
  <section class="band" data-fx="full" aria-label="Ambient loops">
    <div class="loops">
      {#each loops as [loop, label] (loop)}
        <div class="loop" data-loop={loop}><span>{label}</span></div>
      {/each}
    </div>
  </section>
</Story>

<style>
  .band {
    display: grid;
    gap: var(--cl-space-m);
    padding: var(--cl-space-m) var(--cl-space-s);
  }

  .spring {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 18ch), 1fr));
    gap: var(--cl-space-s);
    align-items: center;
  }

  .about {
    display: grid;
  }

  .line {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .curve {
    inline-size: 100%;
    block-size: var(--cl-space-2xl);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-bg-soft);
  }

  .target {
    stroke: var(--cl-color-border-default);
    stroke-dasharray: 2 2;
  }

  .path {
    fill: none;
    stroke: var(--cl-color-accent-fg);
    stroke-width: 2;
    vector-effect: non-scaling-stroke;
  }

  .track {
    container-type: inline-size;
    block-size: var(--cl-space-l);
    border-radius: var(--cl-radius-pill);
    background: var(--cl-color-bg-soft);
    box-shadow: var(--cl-depth-pressed);
  }

  .ball {
    display: block;
    inline-size: var(--cl-space-l);
    block-size: var(--cl-space-l);
    border-radius: var(--cl-radius-pill);
    background: var(--cl-color-accent-fill);
    box-shadow: var(--cl-depth-raised);
  }

  .ball[data-moved] {
    translate: calc(100cqi - var(--cl-space-l)) 0;
  }

  .ball[data-spring="press"] {
    transition: translate var(--cl-spring-press-duration) var(--cl-spring-press);
  }

  .ball[data-spring="lift"] {
    transition: translate var(--cl-spring-lift-duration) var(--cl-spring-lift);
  }

  .ball[data-spring="release"] {
    transition: translate var(--cl-spring-release-duration) var(--cl-spring-release);
  }

  .ball[data-spring="settle"] {
    transition: translate var(--cl-spring-settle-duration) var(--cl-spring-settle);
  }

  .ball[data-spring="float"] {
    transition: translate var(--cl-spring-float-duration) var(--cl-spring-float);
  }

  .ball[data-spring="arrive"] {
    transition: translate var(--cl-spring-arrive-duration) var(--cl-spring-arrive);
  }

  .go {
    min-block-size: var(--cl-size-target);
    border: var(--cl-control-edge-width) solid var(--cl-color-border-default);
    border-radius: var(--cl-control-radius);
    background: var(--cl-color-bg-surface);
    color: var(--cl-color-fg-default);
    font: var(--cl-type-label);
    box-shadow: var(--cl-control-outline-shadow);
  }

  .loops {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 22ch), 1fr));
    gap: var(--cl-space-l);
  }

  .loop {
    position: relative;
    overflow: hidden;
    padding: var(--cl-space-m) var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
    color: var(--cl-color-fg-default);
    box-shadow: var(--cl-depth-rest);
  }

  .loop[data-loop="breathe"] {
    animation: var(--cl-loop-breathe);
    animation-play-state: var(--cl-fx-ambient);
  }

  .loop[data-loop="drift"] {
    animation: var(--cl-loop-drift);
    animation-play-state: var(--cl-fx-ambient);
  }

  .loop[data-loop="glow-pulse"] {
    overflow: visible;
  }

  .loop[data-loop="glow-pulse"]::after {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    box-shadow: var(--cl-glow-wide);
    content: "";
    pointer-events: none;
    animation: var(--cl-loop-glow-pulse);
    animation-play-state: var(--cl-fx-ambient);
  }

  .loop[data-loop="shimmer"]::after {
    position: absolute;
    inset: 0;
    background: linear-gradient(to right, transparent, var(--cl-color-glass-sheen), transparent);
    content: "";
    pointer-events: none;
    animation: var(--cl-loop-shimmer);
    animation-play-state: var(--cl-fx-ambient);
  }
</style>
