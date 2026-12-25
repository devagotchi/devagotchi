<!-- Sheet: a modal panel that rises from the foot of the screen, or slides in from its end edge (side), the native <dialog> opened with showModal() (the browser keeps focus inside it, as for Dialog). At the foot, its top (the handle and the title) can be dragged down: past the threshold in motion/gestures.ts it closes, short of it it springs back. Escape, the close button and a tap outside it close it too. It comes and goes on the settle spring (motion/springs.ts); under reduced motion it appears and goes without moving. What it is for is in Sheet.variants.ts. -->
<script lang="ts">
  import { animate } from "motion";
  import type { Snippet } from "svelte";
  import type { Attachment } from "svelte/attachments";
  import type { HTMLDialogAttributes } from "svelte/elements";
  import { dismisses } from "../../motion/gestures.ts";
  import { reducedMotion } from "../../motion/springs.ts";
  import { springs } from "../../tokens/build/springs.ts";
  import Button from "../Button/Button.svelte";
  import { meta, type SheetSide } from "./Sheet.variants.ts";

  interface Props extends Omit<HTMLDialogAttributes, "children" | "title" | "open" | "onclose"> {
    open?: boolean;
    title: string;
    description?: string;
    children: Snippet;
    closeLabel: string;
    onclose?: () => void;
    side?: SheetSide;
  }

  let { open = $bindable(false), title, description, children, closeLabel, onclose, side = meta.variants.side.default, ...rest }: Props = $props();

  const id = $props.id();
  const titleId = `${id}-title`;
  const descriptionId = `${id}-description`;

  let sheet: HTMLDialogElement | undefined = $state();
  /** The move under way, and a count of moves, so one cut short never closes a sheet opened again. */
  let moving: { stop: () => void } | undefined;
  let moves = 0;
  /** How far a drag has pulled it down, in pixels. */
  let pulled = 0;

  // `open` is the one source of truth; the element follows it.
  $effect(() => {
    if (!sheet) return;
    if (open && !sheet.open) rise(sheet);
    else if (!open && sheet.open) sink(sheet);
  });

  /** Where it comes from and goes to: below the foot, or past the end edge (the left, right to left). */
  function away(element: HTMLDialogElement): { x: number } | { y: number } {
    const box = element.getBoundingClientRect();
    if (side === "bottom") return { y: box.height };
    return { x: getComputedStyle(element).direction === "rtl" ? -box.width : box.width };
  }

  function rise(element: HTMLDialogElement) {
    moves += 1;
    moving?.stop();
    pulled = 0;
    element.style.transform = "";
    element.showModal();
    // The sheet itself takes focus, not its first field: on a phone that would raise the keyboard.
    element.focus();
    if (reducedMotion()) return;
    const from = away(element);
    moving = animate(element, "x" in from ? { x: [from.x, 0] } : { y: [from.y, 0] }, springs.settle);
  }

  function sink(element: HTMLDialogElement) {
    const mine = (moves += 1);
    moving?.stop();
    if (reducedMotion()) {
      element.close();
      return;
    }
    const to = away(element);
    const going = animate(element, "x" in to ? { x: [0, to.x] } : { y: [pulled, to.y] }, springs.settle);
    moving = going;
    void going.then(() => {
      if (mine === moves) element.close();
    });
  }

  /** Back up after a drag that did not go far enough. */
  function back(element: HTMLDialogElement) {
    const from = pulled;
    pulled = 0;
    if (reducedMotion() || from === 0) {
      element.style.transform = "";
      return;
    }
    moving = animate(element, { y: [from, 0] }, springs.settle);
  }

  /** The person closed it: Escape, the close button, a tap outside it, or a drag down. */
  function dismiss() {
    if (!open) return;
    open = false;
    onclose?.();
  }

  // Escape fires `cancel`; the state closes the element, so the two cannot disagree.
  function oncancel(event: Event) {
    event.preventDefault();
    dismiss();
  }

  // The browser closed it on its own (a form with method="dialog"): follow it.
  function onclosed() {
    if (!open) return;
    open = false;
    onclose?.();
  }

  // A tap outside the sheet lands on the <dialog> itself (its backdrop): everything inside it is
  // in `.panel`, so nothing of its own is ever that target.
  const outside: Attachment<HTMLDialogElement> = (element) => {
    const click = (event: MouseEvent) => {
      if (event.target === element) dismiss();
    };
    element.addEventListener("click", click);
    return () => element.removeEventListener("click", click);
  };

  // Dragging its top down: the sheet follows the finger (only down), then closes or springs back.
  const drag: Attachment<HTMLElement> = (handle) => {
    let start: { y: number; at: number; pointer: number } | undefined;
    const down = (event: PointerEvent) => {
      // Only a sheet at the foot is dragged away; one at the end edge closes by its button, Escape or a tap outside.
      if (side !== "bottom" || !event.isPrimary || event.button !== 0 || !sheet) return;
      // A press on the close button is the button's.
      if (event.target instanceof Element && event.target.closest("button")) return;
      start = { y: event.clientY, at: event.timeStamp, pointer: event.pointerId };
      handle.setPointerCapture?.(event.pointerId);
      moving?.stop();
    };
    const move = (event: PointerEvent) => {
      if (!start || !sheet || event.pointerId !== start.pointer) return;
      pulled = Math.max(0, event.clientY - start.y);
      sheet.style.transform = `translateY(${pulled}px)`;
    };
    const up = (event: PointerEvent) => {
      if (!start || !sheet || event.pointerId !== start.pointer) return;
      const begun = start;
      start = undefined;
      if (dismisses(pulled, event.timeStamp - begun.at)) dismiss();
      else back(sheet);
    };
    const cancel = () => {
      if (start && sheet) back(sheet);
      start = undefined;
    };
    const listeners: Array<[string, EventListener]> = [
      ["pointerdown", down as EventListener],
      ["pointermove", move as EventListener],
      ["pointerup", up as EventListener],
      ["pointercancel", cancel],
    ];
    for (const [type, listener] of listeners) handle.addEventListener(type, listener);
    return () => {
      for (const [type, listener] of listeners) handle.removeEventListener(type, listener);
    };
  };
</script>

<dialog
  {...rest}
  bind:this={sheet}
  class="sheet"
  data-side={side}
  tabindex="-1"
  aria-labelledby={titleId}
  aria-describedby={description ? descriptionId : undefined}
  {oncancel}
  onclose={onclosed}
  {@attach outside}
>
  <div class="panel">
    <div class="top" {@attach drag}>
      <span class="grip" aria-hidden="true"></span>
      <header class="head">
        <h2 class="title" id={titleId}>{title}</h2>
        <Button emphasis="quiet" aria-label={closeLabel} onclick={dismiss}>
          <svg class="cross" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
            <path d="M6 6l12 12M18 6L6 18" />
          </svg>
        </Button>
      </header>
    </div>
    <div class="body">
      {#if description}
        <p class="description" id={descriptionId}>{description}</p>
      {/if}
      {@render children()}
    </div>
  </div>
</dialog>

<style>
  /* A modal <dialog> is fixed in the top layer, so its sizes are shares of the screen. */
  .sheet {
    max-inline-size: 100%;
    padding: 0;
    overflow: visible;
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    background: var(--cl-color-bg-surface);
    color: var(--cl-color-fg-default);
    box-shadow: var(--cl-elevation-overlay);
  }

  /* At the foot of the screen: the whole width of a phone, a column on a wider screen, at most most
     of the screen's height. */
  .sheet[data-side="bottom"] {
    inset-block: auto 0;
    inline-size: min(100%, var(--cl-size-dialog));
    max-block-size: 90%;
    margin: auto auto 0;
    border-block-end: none;
    border-start-start-radius: var(--cl-radius-xl);
    border-start-end-radius: var(--cl-radius-xl);
  }

  /* At the end edge: the whole height of the screen, a column wide (the whole width of a phone),
     beside what it is about. */
  .sheet[data-side="end"] {
    inset-block: 0;
    inset-inline: auto 0;
    inline-size: min(100%, var(--cl-size-dialog));
    block-size: 100%;
    max-block-size: 100%;
    margin: 0;
    margin-inline-start: auto;
    border-inline-end: none;
    border-start-start-radius: var(--cl-radius-xl);
    border-end-start-radius: var(--cl-radius-xl);
  }

  /* Only an open sheet is laid out: a closed <dialog> keeps the browser's display: none. */
  .sheet[open] {
    display: flex;
    flex-direction: column;
  }

  .sheet::backdrop {
    background: var(--cl-color-bg-overlay);
  }

  /* Its surface goes on past the screen's edge, so the settle spring's last little bounce never
     shows a gap beside it. */
  .sheet::after {
    position: absolute;
    background: var(--cl-color-bg-surface);
    content: "";
  }

  .sheet[data-side="bottom"]::after {
    inset-inline: 0;
    inset-block-start: 100%;
    block-size: var(--cl-space-xl);
  }

  .sheet[data-side="end"]::after {
    inset-block: 0;
    inset-inline-start: 100%;
    inline-size: var(--cl-space-xl);
  }

  .panel {
    display: flex;
    flex: 1 1 auto;
    flex-direction: column;
    min-block-size: 0;
  }

  /* The top is the handle: the browser leaves a finger on it to the sheet, never to scrolling. */
  .top {
    display: grid;
    flex: none;
    justify-items: center;
    touch-action: none;
    cursor: grab;
  }

  .top:active {
    cursor: grabbing;
  }

  .grip {
    inline-size: var(--cl-space-xl);
    block-size: var(--cl-space-3xs);
    margin-block-start: var(--cl-space-2xs);
    border-radius: var(--cl-radius-pill);
    background: var(--cl-color-fg-muted);
  }

  /* At the end edge nothing is dragged, so there is no handle to see. */
  .sheet[data-side="end"] .grip {
    display: none;
  }

  .sheet[data-side="end"] .top {
    padding-block-start: var(--cl-space-xs);
    touch-action: auto;
    cursor: auto;
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    justify-self: stretch;
    gap: var(--cl-space-s);
    padding-block: var(--cl-space-3xs);
    padding-inline: var(--cl-space-m) var(--cl-space-2xs);
  }

  .title {
    margin: 0;
    font: var(--cl-type-title);
  }

  .cross {
    inline-size: 2ch;
    block-size: 2ch;
    fill: none;
    stroke: currentcolor;
    stroke-width: 2;
    stroke-linecap: round;
  }

  /* What it holds scrolls inside it, and a scroll that reaches its end stays in it. Its foot keeps
     clear of the phone's home bar. */
  .body {
    display: grid;
    align-content: start;
    gap: var(--cl-space-s);
    min-block-size: 0;
    overflow: auto;
    overscroll-behavior: contain;
    padding-inline: var(--cl-space-m);
    padding-block-end: calc(var(--cl-space-m) + env(safe-area-inset-bottom));
  }

  .description {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }
</style>
