<!-- Button: a control that does one thing when pressed. Built in layers (motion/interaction.ts): its surface (fill, edge, shadow) with the wave inside it, and its content, the label and an optional icon. Under a pointer or keyboard focus the label lights, then the icon; pressed, the surface sinks and the wave spreads from where it was pressed; how, depends on its interaction. Its colours are data (components D8): each variant's layers, at rest and lit, are in tokens/component/button.tokens.json, which the token build checks and writes as the [data-cl-button] blocks this button wears. What each variant is for is in Button.variants.ts. -->
<script lang="ts">
  import type { LucideIcon } from "@lucide/svelte";
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";
  import { interaction as answer, type InteractionName } from "../../motion/interaction.ts";
  import { sheen } from "../../motion/physics.ts";
  import Icon from "../Icon/Icon.svelte";
  import type { ButtonVariant } from "../../tokens/build/variants.ts";
  import { meta, type ButtonEmphasis, type ButtonState, type ButtonTone } from "./Button.variants.ts";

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
    /** A state drawn without a hand, so every state can be seen at once (a story, a screenshot). */
    state?: ButtonState;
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
    state,
    ...rest
  }: Props = $props();

  /** The brand is solid only: its gradient is the brand moment (ui.md U18). */
  const worn = $derived<ButtonEmphasis>(tone === "brand" ? "solid" : emphasis);

  /** Its colours: the variant's block from the token build (tokens/component/button.tokens.json). */
  const variant = $derived<ButtonVariant>(`${tone}-${worn}` as ButtonVariant);

  /** What it answers as, when the screen does not say: from what kind of button it is. */
  const kind = $derived<InteractionName>(
    interaction ?? (pressed !== undefined ? "toggle" : tone === "danger" ? "caution" : worn === "solid" ? "commit" : "tap"),
  );
</script>

<button
  {...rest}
  {type}
  class="button"
  data-tone={tone}
  data-emphasis={worn}
  data-interaction={kind}
  data-cl-button={variant}
  data-cl-button-state={pressed ? "on" : undefined}
  data-state={state}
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
  /* Its colours come from its variant's block (the token build, tokens/component/button.tokens.json):
     --surface (and --surface-end, which makes it a gradient), --edge, --label, --icon, --wave and
     --sheen-color at rest, and each with -lit under a hand. Every label and icon is checked there
     against its surface, in each state and mode. This file only says where each layer is drawn. */
  .button {
    position: relative;
    display: inline-flex;
    align-items: stretch;
    min-block-size: var(--cl-size-target);
    min-inline-size: var(--cl-size-target);
    padding: 0;
    border: none;
    border-radius: var(--cl-control-radius);
    background: transparent;
    color: var(--label);
    font: var(--cl-type-label);
    letter-spacing: var(--cl-control-tracking);
    cursor: pointer;
  }

  /* Lit drawn without a hand (state="lit" or "focus"): the surface and its words rise a little, as
     the interaction's lift does under a pointer (motion/interaction.ts). */
  .button:is([data-state="lit"], [data-state="focus"]):enabled :is(.surface, .content) {
    translate: 0 calc(-1 * var(--cl-line-thick));
  }

  /* Keyboard focus drawn without a keyboard (state="focus"): the ring base.css gives :focus-visible. */
  .button[data-state="focus"] {
    outline: var(--cl-focus-width) solid var(--cl-color-border-focus);
    outline-offset: var(--cl-focus-offset);
  }

  /* Disabled: every layer dimmed toward the surface in its own hue (its variant's disabled colours,
     tokens/component/button.tokens.json), its words quiet but legible; no glow, no band under it.
     Never a fade over the page, which turns spring olive and coral brown. Busy keeps its colours: it
     is working, not unavailable. */
  .button:disabled:not([aria-busy="true"]) {
    --surface: var(--surface-disabled);
    --surface-end: var(--surface-end-disabled);
    --edge: var(--edge-disabled);
    --label: var(--label-disabled);
    --icon: var(--icon-disabled);
    --glow: var(--cl-color-none);

    cursor: not-allowed;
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
    border: var(--cl-control-edge-width) solid var(--edge);
    border-radius: var(--cl-control-radius);
    background-color: var(--surface);

    /* The surface holds no words: its colour is its glow's, which the family's control.glow draws
       in currentcolor (a spring halo under the main action, coral under one that destroys). */
    color: var(--glow);
    transition:
      background-color var(--cl-duration-fast) var(--cl-easing-standard),
      border-color var(--cl-duration-fast) var(--cl-easing-standard);
  }

  /* A gradient surface (a variant that gives --surface-end, the brand's): drawn over the fill. With
     no end the gradient is not valid, so nothing is drawn and the fill shows. */
  .surface::before {
    position: absolute;
    inset: 0;
    background: linear-gradient(to bottom right, var(--surface), var(--surface-end));
    content: "";
  }

  /* The pointer's light (physics.ts, sheen()), over the fill and the wave. */
  .surface::after {
    position: absolute;
    inset: 0;
    background-image: radial-gradient(circle at var(--sheen-x, 50%) var(--sheen-y, 50%), var(--sheen, transparent), transparent 60%);
    content: "";
    pointer-events: none;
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

  /* Depth, as the family in scope draws a control (tokens/recipe/family.<name>.tokens.json,
     control.<emphasis>.*): at rest a solid or edged button stands on the page with its lit edge;
     under a hand it rises and its shadow falls further; pressed it is down on the page, its shade
     inside. A quiet one has none until it is pressed. The depth swaps, it never animates (ADR
     0015); the surface's spring carries the move. */
  .button[data-emphasis="solid"] .surface {
    box-shadow: var(--cl-control-solid-shadow), var(--cl-control-glow);
  }

  .button[data-emphasis="outline"] .surface {
    box-shadow: var(--cl-control-outline-shadow);
  }

  .button[data-emphasis="quiet"] .surface {
    box-shadow: var(--cl-control-quiet-shadow);
  }

  /* Disabled, nothing casts a shadow or a glow: it is down on the page, unavailable. */
  .button:disabled:not([aria-busy="true"]) .surface {
    box-shadow: none;
  }

  .button[data-emphasis="solid"]:is(:hover, :focus-visible, [data-state="lit"], [data-state="focus"]):enabled .surface {
    box-shadow: var(--cl-control-solid-shadow-lit), var(--cl-control-glow-lit);
  }

  .button[data-emphasis="outline"]:is(:hover, :focus-visible, [data-state="lit"], [data-state="focus"]):enabled .surface {
    box-shadow: var(--cl-control-outline-shadow-lit);
  }

  .button[data-emphasis="solid"]:is(:active, [data-state="pressed"]):enabled .surface {
    box-shadow: var(--cl-control-solid-shadow-pressed);
  }

  .button[data-emphasis="outline"]:is(:active, [data-state="pressed"]):enabled .surface {
    box-shadow: var(--cl-control-outline-shadow-pressed);
  }

  .button[data-emphasis="quiet"]:is(:active, [data-state="pressed"]):enabled .surface {
    box-shadow: var(--cl-control-quiet-shadow-pressed);
  }

  /* Each interaction's own touch, beyond the motion it shares with the others. */
  .button[data-interaction="tap"] .icon {
    translate: 0 0;
  }

  /* commit: the icon steps forward, toward the side it is on. */
  .button[data-interaction="commit"]:is(:hover, :focus-visible, [data-state="lit"], [data-state="focus"]):enabled .icon[data-at="end"] {
    translate: var(--cl-line-thick) 0;
  }

  .button[data-interaction="commit"]:is(:hover, :focus-visible, [data-state="lit"], [data-state="focus"]):enabled .icon[data-at="start"] {
    translate: calc(-1 * var(--cl-line-thick)) 0;
  }

  /* go: the label is underlined from its start, and the arrow slides on. */
  .button[data-interaction="go"] .label {
    background: linear-gradient(currentcolor, currentcolor) no-repeat 0 100% / 0% var(--cl-line-thin);
    transition:
      color var(--cl-duration-fast) var(--cl-easing-standard),
      background-size var(--cl-duration-normal) var(--cl-easing-standard);
  }

  .button[data-interaction="go"]:is(:hover, :focus-visible, [data-state="lit"], [data-state="focus"]):enabled .label {
    background-size: 100% var(--cl-line-thin);
  }

  .button[data-interaction="go"]:is(:hover, :focus-visible, [data-state="lit"], [data-state="focus"]):enabled .icon[data-at="end"] {
    translate: calc(var(--cl-line-thick) * 2) 0;
  }

  /* toggle: pressed, the wave fills the surface in the on colour it is turning to (interaction.ts). */
  .button[data-interaction="toggle"] {
    --wave: var(--surface-toggle-on);
  }

  /* Under a hand (a pointer, or keyboard focus) every layer takes its lit colour from its variant
     (or a toggle's on state): this file sets no colour of its own, so this always wins. */
  .button:is(:hover, :focus-visible, [data-state="lit"], [data-state="focus"]):enabled {
    --surface: var(--surface-lit);
    --surface-end: var(--surface-end-lit);
    --edge: var(--edge-lit);
    --label: var(--label-lit);
    --icon: var(--icon-lit);
  }

  /* caution: it never rises, so its shadow stays where it is. */
  .button[data-interaction="caution"][data-emphasis="solid"]:is(:hover, :focus-visible, [data-state="lit"], [data-state="focus"]):enabled .surface {
    box-shadow: var(--cl-control-solid-shadow), var(--cl-control-glow);
  }

  .button[data-interaction="caution"][data-emphasis="outline"]:is(:hover, :focus-visible, [data-state="lit"], [data-state="focus"]):enabled .surface {
    box-shadow: var(--cl-control-outline-shadow);
  }
</style>
