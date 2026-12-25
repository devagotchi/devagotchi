<!-- Popover: a small panel a button opens beside itself. Its variants are in Popover.variants.ts. -->
<script lang="ts">
  import { tick, type Snippet } from "svelte";
  import Button from "../Button/Button.svelte";
  import { meta, type PopoverAlign, type PopoverSide } from "./Popover.variants.ts";

  interface Props {
    label: string;
    title: string;
    closeLabel: string;
    children: Snippet;
    /** What the button shows in place of its words (an avatar); the words become its accessible name. */
    trigger?: Snippet;
    open?: boolean;
    align?: PopoverAlign;
    side?: PopoverSide;
  }

  let {
    label,
    title,
    closeLabel,
    children,
    trigger,
    open = $bindable(false),
    align = meta.variants.align.default,
    side = meta.variants.side.default,
  }: Props = $props();

  const id = $props.id();
  const triggerId = `${id}-trigger`;
  const panelId = `${id}-panel`;
  const titleId = `${id}-title`;

  let root: HTMLDivElement | undefined = $state();
  let panel: HTMLDivElement | undefined = $state();

  async function show() {
    open = true;
    await tick();
    panel?.focus();
  }

  /** Closes it; `back` puts focus on the button again (Escape, the close button, the button itself). */
  function hide(back: boolean) {
    if (!open) return;
    open = false;
    if (back) document.getElementById(triggerId)?.focus();
  }

  function toggle() {
    if (open) hide(true);
    else void show();
  }

  function onkeydown(event: KeyboardEvent) {
    if (open && event.key === "Escape") {
      event.preventDefault();
      hide(true);
    }
  }

  // A press anywhere else closes it, and focus stays where the press put it.
  function onpointerdown(event: PointerEvent) {
    if (open && root && !root.contains(event.target as Node | null)) hide(false);
  }

  // Tabbing out of the panel closes it too: it is beside the page, never a trap.
  $effect(() => {
    if (!root) return;
    const element = root;
    const onfocusout = (event: FocusEvent) => {
      const next = event.relatedTarget as Node | null;
      if (next && !element.contains(next)) hide(false);
    };
    element.addEventListener("focusout", onfocusout);
    return () => element.removeEventListener("focusout", onfocusout);
  });
</script>

<svelte:window {onkeydown} {onpointerdown} />

<div bind:this={root} class="popover" data-align={align} data-side={side}>
  <Button
    id={triggerId}
    aria-expanded={open}
    aria-controls={panelId}
    aria-label={trigger ? label : undefined}
    emphasis={trigger ? "quiet" : undefined}
    onclick={toggle}
  >
    {#if trigger}{@render trigger()}{:else}{label}{/if}
  </Button>
  <div bind:this={panel} class="panel" id={panelId} role="dialog" aria-labelledby={titleId} tabindex="-1" hidden={!open}>
    <header class="head">
      <p class="title" id={titleId}>{title}</p>
      <Button emphasis="quiet" aria-label={closeLabel} onclick={() => hide(true)}>
        <svg class="cross" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
          <path d="M6 6l12 12M18 6L6 18" />
        </svg>
      </Button>
    </header>
    <div class="body">
      {@render children()}
    </div>
  </div>
</div>

<style>
  .popover {
    position: relative;
    display: inline-block;
  }

  .panel {
    position: absolute;
    z-index: var(--cl-layer-overlay);
    inline-size: max-content;
    max-inline-size: var(--cl-size-popover);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
    color: var(--cl-color-fg-default);
    box-shadow: var(--cl-elevation-overlay);
  }

  .popover[data-side="below"] .panel {
    inset-block-start: 100%;
    margin-block-start: var(--cl-space-3xs);
  }

  .popover[data-side="above"] .panel {
    inset-block-end: 100%;
    margin-block-end: var(--cl-space-3xs);
  }

  .popover[data-align="start"] .panel {
    inset-inline-start: 0;
  }

  .popover[data-align="end"] .panel {
    inset-inline-end: 0;
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--cl-space-xs);
    padding-inline: var(--cl-space-s) var(--cl-space-3xs);
  }

  .title {
    margin: 0;
    font: var(--cl-type-label);
  }

  .cross {
    inline-size: 2ch;
    block-size: 2ch;
    fill: none;
    stroke: currentcolor;
    stroke-width: 2;
    stroke-linecap: round;
  }

  .body {
    padding-inline: var(--cl-space-s);
    padding-block-end: var(--cl-space-s);
    font: var(--cl-type-body);
  }
</style>
