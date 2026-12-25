<!-- Tooltip: a short hint on a focusable control, on hover and on keyboard focus. Its variants are in Tooltip.variants.ts. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { meta, type TooltipPlacement } from "./Tooltip.variants.ts";

  interface Props {
    text: string;
    children: Snippet<[{ "aria-describedby": string }]>;
    placement?: TooltipPlacement;
  }

  let { text, children, placement = meta.variants.placement.default }: Props = $props();

  const id = $props.id();
  const tipId = `${id}-tip`;

  let root: HTMLSpanElement | undefined = $state();
  let hovered = $state(false);
  let focused = $state(false);
  // Escape hides it until the pointer leaves and focus moves away (WCAG 1.4.13: dismissible).
  let dismissed = $state(false);
  const shown = $derived((hovered || focused) && !dismissed);

  // The listeners go on the wrapper, which is not itself a control: the control inside takes
  // focus, and the wrapper only notices the pointer over either of them and focus within.
  $effect(() => {
    if (!root) return;
    const element = root;
    const settle = () => {
      if (!hovered && !focused) dismissed = false;
    };
    const handlers: Array<[string, (event: Event) => void]> = [
      ["pointerenter", () => (hovered = true)],
      ["pointerleave", () => ((hovered = false), settle())],
      ["focusin", () => (focused = true)],
      [
        "focusout",
        (event) => {
          if (!element.contains((event as FocusEvent).relatedTarget as Node | null)) {
            focused = false;
            settle();
          }
        },
      ],
    ];
    for (const [name, handler] of handlers) element.addEventListener(name, handler);
    return () => {
      for (const [name, handler] of handlers) element.removeEventListener(name, handler);
    };
  });

  function onkeydown(event: KeyboardEvent) {
    if (shown && event.key === "Escape") dismissed = true;
  }
</script>

<svelte:window {onkeydown} />

<span bind:this={root} class="tooltip" data-placement={placement}>
  {@render children({ "aria-describedby": tipId })}
  <span class="tip" id={tipId} role="tooltip" hidden={!shown}>
    <span class="bubble">{text}</span>
  </span>
</span>

<style>
  /* The tip's own padding is the gap to the control, so the pointer can cross onto the hint
     without leaving it. */
  .tooltip {
    position: relative;
    display: inline-flex;
  }

  .tip {
    position: absolute;
    inset-inline-start: 50%;
    z-index: var(--cl-layer-overlay);
    inline-size: max-content;
    max-inline-size: var(--cl-size-popover);
    translate: -50% 0;
  }

  .tooltip[data-placement="above"] .tip {
    inset-block-end: 100%;
    padding-block-end: var(--cl-space-3xs);
  }

  .tooltip[data-placement="below"] .tip {
    inset-block-start: 100%;
    padding-block-start: var(--cl-space-3xs);
  }

  .bubble {
    display: block;
    padding: var(--cl-space-3xs) var(--cl-space-2xs);
    border-radius: var(--cl-radius-s);
    background: var(--cl-color-fg-default);
    color: var(--cl-color-bg-surface);
    font: var(--cl-type-small);
    box-shadow: var(--cl-elevation-overlay);
  }
</style>
