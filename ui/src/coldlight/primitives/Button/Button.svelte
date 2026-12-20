<!-- Button: a control that does one thing when pressed. Built in layers (motion/interaction.ts): its surface (fill, edge, shadow) with the wave inside it, and its content, the label and an optional icon. Under a pointer or keyboard focus the label lights, then the icon; pressed, the surface sinks and the wave spreads from where it was pressed; how, depends on its interaction. Its variants are in Button.variants.ts. -->
<script lang="ts">
  import type { LucideIcon } from "@lucide/svelte";
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";
  import { interaction as answer, type InteractionName } from "../../motion/interaction.ts";
  import { sheen } from "../../motion/physics.ts";
  import Icon from "../Icon/Icon.svelte";
  import { meta, type ButtonEmphasis, type ButtonTone } from "./Button.variants.ts";

  interface Props extends Omit<HTMLButtonAttributes, "children"> {
    children: Snippet;
    tone?: ButtonTone;
    emphasis?: ButtonEmphasis;
    busy?: boolean;
    icon?: LucideIcon;
    iconAt?: "start" | "end";
    interaction?: InteractionName;
    /** A toggle: on or off. Given, the button says so (aria-pressed) and answers as a toggle. */
    pressed?: boolean;
  }

  let {
    children,
    tone = meta.variants.tone.default,
    emphasis = meta.variants.emphasis.default,
    busy = false,
    disabled = false,
    type = "button",
    icon,
    iconAt = "start",
    interaction,
    pressed,
    ...rest
  }: Props = $props();

  /** What it answers as, when the screen does not say: from what kind of button it is. */
  const kind = $derived<InteractionName>(
    interaction ?? (pressed !== undefined ? "toggle" : tone === "danger" ? "caution" : emphasis === "solid" ? "commit" : "tap"),
  );
</script>

<button
  {...rest}
  {type}
  class="button"
  data-tone={tone}
  data-emphasis={emphasis}
  data-interaction={kind}
  disabled={disabled || busy}
  aria-busy={busy || undefined}
  aria-pressed={pressed ?? rest["aria-pressed"]}
  {@attach answer(kind)}
  {@attach sheen()}
>
  <span class="surface" data-layer="surface" aria-hidden="true"><span class="wave" data-layer="wave"></span></span>
  <span class="content" data-layer="content">
    {#if icon && iconAt === "start"}
      <span class="icon" data-at="start"><Icon of={icon} /></span>
    {/if}
    <span class="label">{@render children()}</span>
    {#if icon && iconAt === "end"}
      <span class="icon" data-at="end"><Icon of={icon} /></span>
    {/if}
  </span>
</button>

<style>
  /* A tone names its colours: a fill and the fill under a hand, the label and icon on it at rest and
     lit, its edge and its wave. An emphasis decides which of them it wears. Every pair is checked by
     the token build (READABLE_PAIRS). The accent tone fills with the action colour (ink in light,
     spring in dark) and reads as the accent (ui.md U17). */
  .button {
    position: relative;
    display: inline-flex;
    align-items: stretch;
    min-block-size: var(--cl-size-target);
    min-inline-size: var(--cl-size-target);
    padding: 0;
    border: none;
    border-radius: var(--cl-radius-m);
    background: transparent;
    color: var(--label);
    font: var(--cl-type-label);
    cursor: pointer;
  }

  .button:disabled {
    cursor: not-allowed;
    opacity: var(--cl-opacity-disabled);
  }

  .button[aria-busy="true"] {
    cursor: progress;
  }

  /* The surface: the body that sinks and gives. Only it ever scales, so the words stay crisp. It
     comes first, so the content, positioned after it, is drawn over it. */
  .surface {
    position: absolute;
    inset: 0;
    overflow: hidden;
    border: var(--cl-line-thin) solid var(--edge);
    border-radius: var(--cl-radius-m);
    background: var(--fill);
    background-image: radial-gradient(circle at var(--sheen-x, 50%) var(--sheen-y, 50%), var(--sheen, transparent), transparent 60%);
    transition:
      background-color var(--cl-duration-fast) var(--cl-easing-standard),
      border-color var(--cl-duration-fast) var(--cl-easing-standard),
      box-shadow var(--cl-duration-fast) var(--cl-easing-standard);
  }

  /* The wave: placed and spread by the interaction from where it was pressed. */
  .wave {
    position: absolute;
    border-radius: var(--cl-radius-pill);
    background: var(--wave);
    opacity: 0;
    pointer-events: none;
  }

  .content {
    position: relative;
    display: inline-flex;
    gap: var(--cl-space-2xs);
    align-items: center;
    justify-content: center;
    inline-size: 100%;
    padding-inline: var(--cl-space-s);
  }

  /* The label lights first; the icon follows a beat later (duration.follow). */
  .label {
    color: var(--label);
    transition: color var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .icon {
    display: inline-flex;
    color: var(--icon);
    transition:
      color var(--cl-duration-fast) var(--cl-easing-standard) var(--cl-duration-follow),
      translate var(--cl-duration-fast) var(--cl-easing-standard) var(--cl-duration-follow);
  }

  .button[data-tone="neutral"] {
    --tone: var(--cl-color-fg-default);
    --tone-lit: var(--cl-color-action-fill-lit);
    --on-tone: var(--cl-color-bg-surface);
    --on-tone-lit: var(--cl-color-action-on-fill-lit);
    --tone-edge: var(--cl-color-border-default);
    --tone-ink: var(--cl-color-fg-default);
    --tone-ink-lit: var(--cl-color-accent-fg);
    --tone-icon: var(--cl-color-fg-muted);
    --tone-wave: var(--cl-color-effect-wave);
  }

  .button[data-tone="accent"] {
    --tone: var(--cl-color-action-fill);
    --tone-lit: var(--cl-color-action-fill-lit);
    --on-tone: var(--cl-color-action-on-fill);
    --on-tone-lit: var(--cl-color-action-on-fill-lit);
    --tone-edge: var(--cl-color-accent-fg);
    --tone-ink: var(--cl-color-accent-fg);
    --tone-ink-lit: var(--cl-color-accent-fg-lit);
    --tone-icon: var(--cl-color-accent-fg);
    --tone-wave: var(--cl-color-effect-wave);
  }

  .button[data-tone="danger"] {
    --tone: var(--cl-color-danger-fill);
    --tone-lit: var(--cl-color-danger-fill-lit);
    --on-tone: var(--cl-color-danger-on-fill);
    --on-tone-lit: var(--cl-color-danger-on-fill-lit);
    --tone-edge: var(--cl-color-danger-fg);
    --tone-ink: var(--cl-color-danger-fg);
    --tone-ink-lit: var(--cl-color-danger-fg-lit);
    --tone-icon: var(--cl-color-danger-fg);
    --tone-wave: var(--cl-color-danger-subtle);
  }

  .button[data-emphasis="solid"] {
    --fill: var(--tone);
    --fill-lit: var(--tone-lit);
    --edge: var(--tone);
    --edge-lit: var(--tone-lit);
    --label: var(--on-tone);
    --label-lit: var(--on-tone-lit);
    --icon: var(--on-tone);
    --icon-lit: var(--on-tone-lit);
    --wave: var(--cl-color-effect-wave-on-fill);
    --sheen-color: var(--cl-color-effect-sheen-on-fill);
  }

  .button[data-emphasis="outline"] {
    --fill: var(--cl-color-bg-surface);
    --fill-lit: var(--cl-color-bg-soft);
    --edge: var(--tone-edge);
    --edge-lit: var(--tone-ink-lit);
    --label: var(--tone-ink);
    --label-lit: var(--tone-ink-lit);
    --icon: var(--tone-icon);
    --icon-lit: var(--tone-ink-lit);
    --wave: var(--tone-wave);
  }

  .button[data-emphasis="quiet"] {
    --fill: transparent;
    --fill-lit: var(--cl-color-bg-soft);
    --edge: transparent;
    --edge-lit: transparent;
    --label: var(--tone-ink);
    --label-lit: var(--tone-ink-lit);
    --icon: var(--tone-icon);
    --icon-lit: var(--tone-ink-lit);
    --wave: var(--tone-wave);
  }

  /* Flat vector depth: a solid or edged button's surface stands on the page, its shadow grows
     under a hand and goes while it is pressed. A quiet one has none. */
  .button:is([data-emphasis="solid"], [data-emphasis="outline"]) .surface {
    box-shadow: var(--cl-elevation-rest);
  }

  .button:is([data-emphasis="solid"], [data-emphasis="outline"]):is(:hover, :focus-visible):enabled .surface {
    box-shadow: var(--cl-elevation-lift);
  }

  /* Pressed, nothing casts a shadow: the surface is down on the page. */
  .button:is([data-emphasis="solid"], [data-emphasis="outline"]):active:enabled .surface {
    box-shadow: none;
  }

  /* Each interaction's own touch, beyond the motion it shares with the others. */
  .button[data-interaction="tap"] .icon {
    translate: 0 0;
  }

  /* commit: the icon steps forward, toward the side it is on. */
  .button[data-interaction="commit"]:is(:hover, :focus-visible):enabled .icon[data-at="end"] {
    translate: var(--cl-line-thick) 0;
  }

  .button[data-interaction="commit"]:is(:hover, :focus-visible):enabled .icon[data-at="start"] {
    translate: calc(-1 * var(--cl-line-thick)) 0;
  }

  /* go: the label is underlined from its start, and the arrow slides on. */
  .button[data-interaction="go"] .label {
    background: linear-gradient(currentcolor, currentcolor) no-repeat 0 100% / 0% var(--cl-line-thin);
    transition:
      color var(--cl-duration-fast) var(--cl-easing-standard),
      background-size var(--cl-duration-normal) var(--cl-easing-standard);
  }

  .button[data-interaction="go"]:is(:hover, :focus-visible):enabled .label {
    background-size: 100% var(--cl-line-thin);
  }

  .button[data-interaction="go"]:is(:hover, :focus-visible):enabled .icon[data-at="end"] {
    translate: calc(var(--cl-line-thick) * 2) 0;
  }

  /* toggle: on, it stands in the accent's subtle fill with an accent edge, and stays so. */
  .button[data-interaction="toggle"][aria-pressed="true"] {
    --fill: var(--cl-color-accent-subtle);
    --fill-lit: var(--cl-color-accent-subtle);
    --edge: var(--cl-color-accent-fg);
    --edge-lit: var(--cl-color-accent-fg-lit);
    --label: var(--cl-color-fg-default);
    --label-lit: var(--cl-color-accent-fg-lit);
    --icon: var(--cl-color-accent-fg);
    --icon-lit: var(--cl-color-accent-fg-lit);
  }

  /* Under a hand (a pointer, or keyboard focus) every layer takes its lit colour: after every tone,
     emphasis and state has said what its colours are, so this always wins. */
  .button:is(:hover, :focus-visible):enabled {
    --fill: var(--fill-lit);
    --edge: var(--edge-lit);
    --label: var(--label-lit);
    --icon: var(--icon-lit);
  }

  /* caution: it never rises, so its shadow stays where it is. */
  .button[data-interaction="caution"]:is([data-emphasis="solid"], [data-emphasis="outline"]):is(:hover, :focus-visible):enabled .surface {
    box-shadow: var(--cl-elevation-rest);
  }
</style>
