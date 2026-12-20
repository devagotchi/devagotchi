<!-- Switch: turns one thing on or off. A native button with the switch role, labelled by its words, built in layers (motion/interaction.ts): the track (the surface, with the wave inside it) and the knob over it, which slides to the end it is at. Under a pointer or keyboard focus the track and knob light and the knob floats a little above the track; pressed, the track sinks and gives and a wave in the colour it is turning to spreads from where it was pressed; let go, the knob slides across and settles. Its colours are data (components D8): each position's layers, at rest and lit, are in tokens/component/switch.tokens.json, which the token build checks (its edge on the page, its knob on its track, its mark on its knob) and writes as the [data-cl-switch] blocks it wears. What it is for is in Switch.variants.ts. -->
<script lang="ts">
  import { Check } from "@lucide/svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";
  import { interaction as answer } from "../../motion/interaction.ts";
  import Icon from "../Icon/Icon.svelte";
  import type { SwitchVariant } from "../../tokens/build/variants.ts";

  interface Props extends Omit<HTMLButtonAttributes, "children" | "role" | "onchange" | "value" | "type"> {
    /** What it turns on or off, in a few words. */
    label: string;
    checked?: boolean;
    hint?: string;
    busy?: boolean;
    /** In a native form, the field it sends: `on` or `off`. */
    name?: string;
    onchange?: (checked: boolean) => void;
  }

  let {
    label,
    checked = $bindable(false),
    hint,
    busy = false,
    disabled = false,
    name,
    onchange,
    "aria-describedby": describedBy,
    ...rest
  }: Props = $props();

  // One id per switch, so its hint finds it however many a screen has.
  const id = $props.id();
  const hintId = `${id}-hint`;
  const describedby = $derived([describedBy, hint ? hintId : undefined].filter(Boolean).join(" ") || undefined);

  /** Its colours: the position's block from the token build (tokens/component/switch.tokens.json). */
  const position = $derived<SwitchVariant>(checked ? "on" : "off");

  function flip() {
    checked = !checked;
    onchange?.(checked);
  }
</script>

<div class="switch">
  <button
    {...rest}
    {id}
    type="button"
    role="switch"
    class="control"
    aria-checked={checked}
    aria-busy={busy || undefined}
    aria-describedby={describedby}
    disabled={disabled || busy}
    data-interaction="toggle"
    data-position={position}
    data-cl-switch={position}
    onclick={flip}
    {@attach answer("toggle")}
  >
    <span class="label">{label}</span>
    <span class="rail" aria-hidden="true">
      <span class="track" data-layer="surface"><span class="wave" data-layer="wave"></span></span>
      <span class="knob" data-layer="content"><span class="mark"><Icon of={Check} /></span></span>
    </span>
  </button>
  {#if hint}
    <p class="hint" id={hintId}>{hint}</p>
  {/if}
  {#if name}
    <input type="hidden" {name} value={checked ? "on" : "off"} />
  {/if}
</div>

<style>
  /* Its colours come from its position's block (the token build, tokens/component/switch.tokens.json):
     --track, --edge, --knob, --mark and --wave at rest, and each with -lit under a hand. Each one a
     person must see is checked there, in each state and mode. This file only says where each layer
     is drawn. */
  .switch {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  /* The whole row is the control: its words and its track, at least 48 dp high. */
  .control {
    display: flex;
    gap: var(--cl-space-s);
    align-items: center;
    justify-content: space-between;
    min-block-size: var(--cl-size-target);
    padding: 0;
    border: none;
    background: transparent;
    color: var(--cl-color-fg-default);
    font: var(--cl-type-label);
    text-align: start;
    cursor: pointer;
  }

  .control:disabled {
    cursor: not-allowed;
    opacity: var(--cl-opacity-disabled);
  }

  .control[aria-busy="true"] {
    cursor: progress;
  }

  .hint {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  /* The rail holds the track and the knob over it; it never moves itself. */
  .rail {
    position: relative;
    flex: none;
    inline-size: var(--cl-size-track);
    block-size: var(--cl-size-track-thick);
  }

  /* The track: the body that sinks and gives. Only it ever scales. */
  .track {
    position: absolute;
    inset: 0;
    overflow: hidden;
    border: var(--cl-line-thick) solid var(--edge);
    border-radius: var(--cl-radius-pill);
    background-color: var(--track);
    transition:
      background-color var(--cl-duration-fast) var(--cl-easing-standard),
      border-color var(--cl-duration-fast) var(--cl-easing-standard);
  }

  /* The wave: placed and spread by the interaction from where it was pressed, in the colour the
     switch is turning to. */
  .wave {
    position: absolute;
    border-radius: var(--cl-radius-pill);
    background: var(--wave);
    opacity: 0;
    pointer-events: none;
  }

  /* The knob: drawn over the track at the end it is at, standing on it with a shadow. The
     interaction floats it (transform); the slide is its own property (translate), so the two add. */
  .knob {
    --inset: calc((var(--cl-size-track-thick) - var(--cl-size-knob)) / 2);

    position: absolute;
    inset-block-start: var(--inset);
    inset-inline-start: var(--inset);
    display: grid;
    place-items: center;
    inline-size: var(--cl-size-knob);
    block-size: var(--cl-size-knob);
    border-radius: var(--cl-radius-pill);
    background: var(--knob);
    box-shadow: var(--cl-elevation-rest);
    transition:
      background-color var(--cl-duration-fast) var(--cl-easing-standard),
      box-shadow var(--cl-duration-fast) var(--cl-easing-standard),
      translate var(--cl-duration-normal) var(--cl-easing-standard);
  }

  .control[data-position="on"] .knob {
    translate: calc(var(--cl-size-track) - var(--cl-size-knob) - 2 * var(--inset)) 0;
  }

  /* Right to left, on is at the other end. */
  .control[data-position="on"]:dir(rtl) .knob {
    translate: calc(-1 * (var(--cl-size-track) - var(--cl-size-knob) - 2 * var(--inset))) 0;
  }

  /* The mark: the check, so the position never rests on colour alone. Only the on position gives
     it a colour (switch.tokens.json); off, it has none and draws nothing. It comes a beat after the
     knob. */
  .mark {
    display: inline-flex;
    color: var(--mark, transparent);
    transition: color var(--cl-duration-fast) var(--cl-easing-standard) var(--cl-duration-follow);
  }

  /* Under a hand (a pointer, or keyboard focus) every layer takes its lit colour from its position,
     and the knob's shadow grows: it is lifted, ready to slide. */
  .control:is(:hover, :focus-visible):enabled {
    --track: var(--track-lit);
    --edge: var(--edge-lit);
    --knob: var(--knob-lit);
    --mark: var(--mark-lit);
  }

  .control:is(:hover, :focus-visible):enabled .knob {
    box-shadow: var(--cl-elevation-lift);
  }

  /* Pressed, the knob is down on the track. */
  .control:active:enabled .knob {
    box-shadow: none;
  }
</style>
