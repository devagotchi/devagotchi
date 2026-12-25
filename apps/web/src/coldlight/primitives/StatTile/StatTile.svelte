<!-- StatTile: one figure a dashboard is watched for. Its label, the figure (a count counts up to it), how it moved against the period before (an arrow and words, coloured by whether that way is wanted), its shape over time as a Sparkline, and a link that covers the tile to the rows behind it. Loading, it keeps its shape and shimmers; empty or failed, its message stands where the figure was. What it is for is in StatTile.variants.ts. -->
<script lang="ts">
  import { ArrowRight, CircleAlert, Minus, TrendingDown, TrendingUp } from "@lucide/svelte";
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";
  import CountUp from "../CountUp/CountUp.svelte";
  import Icon from "../Icon/Icon.svelte";
  import Sparkline from "../Sparkline/Sparkline.svelte";
  import type { SparklineTone } from "../Sparkline/Sparkline.variants.ts";
  import { meta, readingOf, type StatTileChange, type StatTileSize, type StatTileState, type StatTileUpIs } from "./StatTile.variants.ts";

  interface Props extends Omit<HTMLAttributes<HTMLDivElement>, "children" | "role"> {
    label: string;
    value?: string | number;
    change?: StatTileChange;
    upIs?: StatTileUpIs;
    spark?: { values: number[]; label: string; valueText: string; tone?: SparklineTone };
    href?: string;
    linkLabel?: string;
    state?: StatTileState;
    message?: string;
    action?: Snippet;
    size?: StatTileSize;
  }

  let {
    label,
    value,
    change,
    upIs = "good",
    spark,
    href,
    linkLabel,
    state = meta.variants.state.default,
    message,
    action,
    size = meta.variants.size.default,
    ...rest
  }: Props = $props();

  const id = $props.id();
  const labelId = `${id}-label`;
  const reading = $derived(readingOf(change?.direction, upIs));
  const arrow = $derived(change?.direction === "up" ? TrendingUp : change?.direction === "down" ? TrendingDown : Minus);
  const linked = $derived(Boolean(href && linkLabel) && state !== "loading");
</script>

<div
  {...rest}
  class="tile"
  role="group"
  aria-labelledby={labelId}
  aria-busy={state === "loading" || undefined}
  data-size={size}
  data-state={state}
  data-reading={reading}
  data-linked={linked || undefined}
>
  <div class="body">
    <div class="words">
      <p class="label" id={labelId}>{label}</p>
      {#if state === "ready"}
        <p class="figure">
          {#if typeof value === "number"}<CountUp {value} size="inline" />{:else}{value}{/if}
        </p>
        {#if change}
          <p class="change" data-direction={change.direction}><span class="arrow"><Icon of={arrow} /></span><span>{change.text}</span></p>
        {/if}
      {:else if state === "loading"}
        <span class="bone figure-bone" aria-hidden="true"></span>
        <span class="bone line-bone" aria-hidden="true"></span>
        {#if message}<span class="unseen">{message}</span>{/if}
      {:else if message}
        <p class="message">
          {#if state === "error"}<Icon of={CircleAlert} />{/if}<span>{message}</span>
        </p>
      {/if}
    </div>
    {#if state === "ready" && spark && spark.values.length > 1}
      <Sparkline values={spark.values} label={spark.label} valueText={spark.valueText} tone={spark.tone} caption="hidden" />
    {:else if state === "loading" && spark}
      <span class="bone spark-bone" aria-hidden="true"></span>
    {/if}
    {#if action}
      <div class="action">{@render action()}</div>
    {/if}
    {#if linked}
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the caller gives the address, resolved where it is made -->
      <a class="link" {href}><span>{linkLabel}</span><span class="go"><Icon of={ArrowRight} /></span></a>
    {/if}
  </div>
</div>

<style>
  /* The tile decides its own layout from its own width (ui.md U4): a hero tile wide enough puts its
     sparkline beside its words. */
  .tile {
    position: relative;
    container-type: inline-size;
    min-inline-size: 0;
    padding: var(--pad);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
    color: var(--cl-color-fg-default);
    transition:
      border-color var(--cl-duration-fast) var(--cl-easing-standard),
      box-shadow var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .body {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    align-content: start;
    gap: var(--gap);
  }

  .words {
    display: grid;
    gap: var(--cl-space-3xs);
    min-inline-size: 0;
  }

  .label,
  .figure,
  .change,
  .message {
    margin: 0;
  }

  .label {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
    overflow-wrap: anywhere;
  }

  .figure {
    font-variant-numeric: tabular-nums;
    overflow-wrap: anywhere;
  }

  /* The change: an arrow and its words on a quiet pill in the colour of how it reads. */
  .change {
    display: inline-flex;
    align-items: center;
    justify-self: start;
    gap: var(--cl-space-3xs);
    padding-inline: var(--cl-space-2xs);
    border-radius: var(--cl-radius-pill);
    background: var(--change-fill);
    color: var(--change-ink);
    font: var(--cl-type-small);
  }

  .tile[data-reading="good"] {
    --change-fill: var(--cl-color-success-subtle);
    --change-ink: var(--cl-color-success-fg);
  }

  .tile[data-reading="bad"] {
    --change-fill: var(--cl-color-danger-subtle);
    --change-ink: var(--cl-color-danger-fg);
  }

  .tile[data-reading="neutral"] {
    --change-fill: var(--cl-color-bg-soft);
    --change-ink: var(--cl-color-fg-default);
  }

  /* Time runs the other way right to left, and so do its arrows. */
  .arrow {
    display: inline-flex;
  }

  .arrow:dir(rtl) {
    transform: scaleX(-1);
  }

  .message {
    display: flex;
    align-items: flex-start;
    gap: var(--cl-space-3xs);
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-body);
  }

  .tile[data-state="ready"] .figure {
    color: var(--cl-color-fg-default);
  }

  .tile[data-state="empty"] .message {
    color: var(--cl-color-fg-muted);
  }

  .tile[data-state="error"] .message {
    color: var(--cl-color-danger-fg);
  }

  /* Loading: the tile's own shape, so nothing moves when the figure comes. The light passes across
     it slowly; under reduced motion every duration is 0ms and it stays still. */
  .tile[data-state="loading"] {
    cursor: progress;
  }

  .bone {
    display: block;
    border-radius: var(--cl-radius-s);
    background: linear-gradient(to right, var(--cl-color-bg-soft) 30%, var(--cl-color-bg-surface) 50%, var(--cl-color-bg-soft) 70%);
    background-size: 300% 100%;
    animation: shimmer calc(var(--cl-duration-normal) * 8) linear infinite;
  }

  .figure-bone {
    inline-size: 60%;
    block-size: var(--bone);
  }

  .line-bone {
    inline-size: 40%;
    block-size: var(--cl-step--1);
  }

  .spark-bone {
    block-size: var(--cl-space-xl);
  }

  .unseen {
    position: absolute;
    inline-size: 1ch;
    block-size: 1ch;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* An action stands above the link that covers the tile, so it is its own target. */
  .action {
    position: relative;
    z-index: var(--cl-layer-sticky);
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
  }

  /* The link covers the whole tile; its words say where it goes, and the arrow slides on under a hand. */
  .link {
    display: inline-flex;
    align-items: center;
    justify-self: start;
    gap: var(--cl-space-3xs);
    min-block-size: var(--cl-size-target);
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
    text-decoration: none;
  }

  .link::after {
    position: absolute;
    inset: 0;
    border-radius: inherit;
    content: "";
  }

  .link:focus-visible {
    outline: none;
  }

  .go {
    display: inline-flex;
    transition: translate var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .go:dir(rtl) {
    transform: scaleX(-1);
  }

  .tile[data-linked]:hover,
  .tile[data-linked]:focus-within {
    border-color: var(--cl-color-accent-fg);
    box-shadow: var(--cl-elevation-lift);
  }

  .tile[data-linked]:has(.link:focus-visible) {
    outline: var(--cl-focus-width) solid var(--cl-color-border-focus);
    outline-offset: var(--cl-focus-offset);
  }

  .tile[data-linked]:hover .link {
    color: var(--cl-color-accent-fg-lit);
    text-decoration: underline;
  }

  .tile[data-linked]:is(:hover, :focus-within) .go {
    translate: var(--cl-space-3xs) 0;
  }

  .tile[data-linked]:is(:hover, :focus-within) .go:dir(rtl) {
    translate: calc(var(--cl-space-3xs) * -1) 0;
  }

  /* Sizes: how large the figure stands, and the room around it. */
  .tile[data-size="compact"] {
    --pad: var(--cl-space-xs);
    --gap: var(--cl-space-3xs);
    --bone: var(--cl-step-1);
  }

  .tile[data-size="compact"] .figure {
    font: var(--cl-type-title);
  }

  .tile[data-size="standard"] {
    --pad: var(--cl-space-s);
    --gap: var(--cl-space-2xs);
    --bone: var(--cl-step-3);
  }

  .tile[data-size="standard"] .figure {
    font: var(--cl-type-heading);
  }

  .tile[data-size="hero"] {
    --pad: var(--cl-space-m);
    --gap: var(--cl-space-xs);
    --bone: var(--cl-step-4);
  }

  .tile[data-size="hero"] .figure {
    font: var(--cl-type-figure);
  }

  @container (min-inline-size: 48ch) {
    .tile[data-size="hero"] .body {
      grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
      align-items: end;
    }

    .tile[data-size="hero"] .action,
    .tile[data-size="hero"] .link {
      grid-column: 1 / -1;
    }
  }

  @keyframes shimmer {
    from {
      background-position: 100% 0;
    }

    to {
      background-position: 0 0;
    }
  }
</style>
