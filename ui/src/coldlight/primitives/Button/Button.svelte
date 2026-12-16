<!-- Button: a control that does one thing when pressed. Its variants are in Button.variants.ts. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { HTMLButtonAttributes } from "svelte/elements";
  import { meta, type ButtonEmphasis, type ButtonTone } from "./Button.variants.ts";

  interface Props extends Omit<HTMLButtonAttributes, "children"> {
    children: Snippet;
    tone?: ButtonTone;
    emphasis?: ButtonEmphasis;
    busy?: boolean;
  }

  let {
    children,
    tone = meta.variants.tone.default,
    emphasis = meta.variants.emphasis.default,
    busy = false,
    disabled = false,
    type = "button",
    ...rest
  }: Props = $props();
</script>

<button
  {...rest}
  {type}
  class="button"
  data-tone={tone}
  data-emphasis={emphasis}
  disabled={disabled || busy}
  aria-busy={busy || undefined}
>
  {@render children()}
</button>

<style>
  /* A tone names its colours (a fill, what stands on the fill, and how it reads on a surface);
     an emphasis decides where they go. The accent tone fills with the action colour (ink in
     light, spring in dark) and reads as the accent (ui.md U17). */
  .button {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--cl-space-3xs);
    min-block-size: var(--cl-size-target);
    min-inline-size: var(--cl-size-target);
    padding-inline: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--edge);
    border-radius: var(--cl-radius-m);
    background: var(--fill);
    color: var(--ink);
    font: var(--cl-type-label);
    cursor: pointer;
    transition:
      background-color var(--cl-duration-fast) var(--cl-easing-standard),
      box-shadow var(--cl-duration-fast) var(--cl-easing-standard),
      translate var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .button:disabled {
    cursor: not-allowed;
    opacity: var(--cl-opacity-disabled);
  }

  .button[aria-busy="true"] {
    cursor: progress;
  }

  .button[data-tone="neutral"] {
    --tone: var(--cl-color-text);
    --tone-hover: var(--cl-color-text-muted);
    --on-tone: var(--cl-color-surface);
    --tone-edge: var(--cl-color-border);
    --tone-ink: var(--cl-color-text);
  }

  .button[data-tone="accent"] {
    --tone: var(--cl-color-action);
    --tone-hover: var(--cl-color-action-hover);
    --on-tone: var(--cl-color-on-action);
    --tone-edge: var(--cl-color-accent);
    --tone-ink: var(--cl-color-accent);
  }

  .button[data-tone="danger"] {
    --tone: var(--cl-color-danger);
    --tone-hover: var(--cl-color-danger-hover);
    --on-tone: var(--cl-color-on-danger);
    --tone-edge: var(--cl-color-danger);
    --tone-ink: var(--cl-color-danger);
  }

  .button[data-emphasis="solid"] {
    --fill: var(--tone);
    --ink: var(--on-tone);
    --edge: var(--tone);

    box-shadow: var(--cl-elevation-rest);
  }

  .button[data-emphasis="solid"]:hover:enabled {
    --fill: var(--tone-hover);
    --edge: var(--tone-hover);
  }

  .button[data-emphasis="outline"] {
    --fill: var(--cl-color-surface);
    --ink: var(--tone-ink);
    --edge: var(--tone-edge);

    box-shadow: var(--cl-elevation-rest);
  }

  .button[data-emphasis="quiet"] {
    --fill: transparent;
    --ink: var(--tone-ink);
    --edge: transparent;
  }

  .button:is([data-emphasis="outline"], [data-emphasis="quiet"]):hover:enabled {
    --fill: var(--cl-color-surface-sunk);
  }

  /* Flat vector depth: a solid or outline button stands on the page (elevation.rest, set with its
     emphasis), rises under a pointer and goes down when pressed. Reduced motion sets the
     durations to 0ms, so it only changes. */
  .button:is([data-emphasis="solid"], [data-emphasis="outline"]):hover:enabled {
    box-shadow: var(--cl-elevation-lift);
    translate: 0 calc(-1 * var(--cl-line-thin));
  }

  .button:is([data-emphasis="solid"], [data-emphasis="outline"]):active:enabled {
    box-shadow: none;
    translate: 0 var(--cl-line-thick);
  }
</style>
