// How a hand moves around the app on a phone (ui.md U18, U22 Q16; mobile-navigation.md), as
// decisions that need no browser, so each one is tested alone, and the few listeners that feed them:
// - a swipe left or right on a page goes to the next or previous place. It never starts within
//   `edge` of either side of the screen (the phone takes those for Back), in a field, a table or
//   code, in anything that scrolls sideways, or in anything marked `data-no-swipe`. It must go
//   mostly sideways, and either far (a share of the screen's width) or fast (a flick);
// - a swipe up that starts on the tab bar opens the Go-to sheet;
// - a sheet dragged down far enough, or flicked down, closes.
// Every gesture is also a tap (WCAG 2.5.1): the tabs, the More button, the sheet's close button.
// Under reduced motion nothing slides: the page changes, and the gesture still counts.

import { animate } from "motion";
import type { Attachment } from "svelte/attachments";
import { springs } from "../tokens/build/springs.ts";
import { reducedMotion } from "./springs.ts";

export const gesture = {
  /** Pixels at each side of the screen where a swipe may not start. */
  edge: 24,
  /** Pixels a finger moves before its direction is decided. */
  slop: 12,
  /** How many times more sideways than up or down a swipe must go. */
  sideways: 1.5,
  /** The share of the screen's width a slow swipe must cover. */
  share: 0.25,
  /** A flick: at least this fast (pixels a millisecond) and this far (pixels). */
  flick: { speed: 0.5, distance: 48 },
  /** A swipe up on the tab bar: at least this far up, at most this far sideways (pixels). */
  up: { distance: 40, drift: 40 },
  /** A sheet dragged down this far closes; so does one flicked down at least `flick` pixels. */
  drag: { distance: 90, speed: 0.5, flick: 24 },
  /** How far a page follows the finger: toward a place there is, and toward an end. */
  follow: { toward: 0.4, end: 0.12 },
  /** The share of its width a page arrives from, on the side it was reached from. */
  arrive: 0.3,
} as const;

/** Which way a swipe goes: to the next place (the finger moved left) or the previous one. */
export type Way = "next" | "prev";

/** A finger's move: how far across and down (pixels), and in how long (milliseconds). */
export interface Move {
  dx: number;
  dy: number;
  ms: number;
}

/** Whether a touch at `x`, on a screen `width` wide, is clear of both of its edges. */
export function clearOfEdges(x: number, width: number): boolean {
  return x > gesture.edge && x < width - gesture.edge;
}

/** The direction a move has taken once it has gone far enough to tell, or undefined until then. */
export function axisOf(dx: number, dy: number): "x" | "y" | undefined {
  if (Math.abs(dx) + Math.abs(dy) <= gesture.slop) return undefined;
  return Math.abs(dx) > Math.abs(dy) * gesture.sideways ? "x" : "y";
}

/** Where a finished move on a screen `width` wide goes: the next place, the previous, or nowhere. */
export function swipeOf(move: Move, width: number): Way | undefined {
  if (axisOf(move.dx, move.dy) !== "x") return undefined;
  const across = Math.abs(move.dx);
  const far = across > width * gesture.share;
  const fast = across / Math.max(1, move.ms) > gesture.flick.speed && across > gesture.flick.distance;
  if (!far && !fast) return undefined;
  return move.dx < 0 ? "next" : "prev";
}

/** Whether a move that started on the tab bar was a swipe up. */
export function swipesUp(dx: number, dy: number): boolean {
  return dy < -gesture.up.distance && Math.abs(dx) < gesture.up.drift;
}

/** Whether a sheet dragged `dy` pixels down in `ms` milliseconds closes. */
export function dismisses(dy: number, ms: number): boolean {
  return dy > gesture.drag.distance || (dy > gesture.drag.flick && dy / Math.max(1, ms) > gesture.drag.speed);
}

/** How far a page follows a finger `dx` across: less toward an end, where there is no place. */
export function follow(dx: number, toward: boolean): number {
  return Math.round(dx * (toward ? gesture.follow.toward : gesture.follow.end));
}

/** What keeps a touch for itself: a field, a table, code, or anything marked so. */
const OWN = "input, textarea, select, [contenteditable], table, pre, [data-no-swipe]";

/** Whether a touch on `target` belongs to something inside `area` that answers it itself: one of
 *  `OWN`, or anything that scrolls sideways. */
export function ownsTouch(target: Element | null, area: Element): boolean {
  for (let element = target; element && element !== area; element = element.parentElement) {
    if (element.matches(OWN)) return true;
    if (element.scrollWidth > element.clientWidth + 1) {
      const overflow = getComputedStyle(element).overflowX;
      if (overflow === "auto" || overflow === "scroll") return true;
    }
  }
  return false;
}

export interface SwipeOptions {
  /** Whether there is a place that way. */
  has: (way: Way) => boolean;
  /** Go there. */
  go: (way: Way) => void;
}

/** Listens for sideways swipes that start on `area`, which follows the finger while it moves and
 *  settles back when the swipe goes nowhere. The listeners are on the document, so a quick second
 *  swipe while a page still slides in counts too. Returns what stops listening. */
export function swipeBetween(area: HTMLElement, options: SwipeOptions): () => void {
  let start: { x: number; y: number; at: number; axis: "x" | "y" | undefined } | undefined;
  const still = reducedMotion();
  const settle = (from: number) => {
    if (still || from === 0) rest(area);
    else glide(area, { x: [from, 0] });
  };
  let offset = 0;

  const down = (event: TouchEvent) => {
    const touch = event.touches[0];
    const target = event.target instanceof Element ? event.target : null;
    start =
      event.touches.length === 1 && touch && target && area.contains(target) && clearOfEdges(touch.clientX, window.innerWidth) && !ownsTouch(target, area)
        ? { x: touch.clientX, y: touch.clientY, at: event.timeStamp, axis: undefined }
        : undefined;
    offset = 0;
    // A finger on a page still sliding in puts it in its place at once.
    if (start) {
      halt(area);
      rest(area);
    }
  };
  const move = (event: TouchEvent) => {
    const touch = event.touches[0];
    if (!start || !touch) return;
    const dx = touch.clientX - start.x;
    start.axis ??= axisOf(dx, touch.clientY - start.y);
    if (start.axis !== "x" || still) return;
    offset = follow(dx, options.has(dx < 0 ? "next" : "prev"));
    area.style.transform = `translateX(${offset}px)`;
  };
  const up = (event: TouchEvent) => {
    const touch = event.changedTouches[0];
    const begun = start;
    start = undefined;
    if (!begun || !touch || begun.axis !== "x") return;
    const way = swipeOf({ dx: touch.clientX - begun.x, dy: touch.clientY - begun.y, ms: event.timeStamp - begun.at }, window.innerWidth);
    if (way && options.has(way)) {
      rest(area);
      options.go(way);
      return;
    }
    settle(offset);
  };
  const cancel = () => {
    if (start?.axis === "x") settle(offset);
    start = undefined;
  };

  const listeners: Array<[string, EventListener]> = [
    ["touchstart", down as EventListener],
    ["touchmove", move as EventListener],
    ["touchend", up as EventListener],
    ["touchcancel", cancel],
  ];
  for (const [type, listener] of listeners) document.addEventListener(type, listener, { passive: true });
  return () => {
    for (const [type, listener] of listeners) document.removeEventListener(type, listener);
    halt(area);
    rest(area);
  };
}

/** A page at rest wears no transform of its own: one left behind would hold anything fixed inside
 *  it to the page instead of the screen. */
function rest(area: HTMLElement): void {
  area.style.removeProperty("transform");
  area.style.removeProperty("opacity");
}

/** The slide each page is in, so a new one, or a finger, stops it first. */
const moving = new WeakMap<HTMLElement, { stop: () => void }>();

/** Stops a page's slide where it is; it does not come to rest on its own after. */
function halt(area: HTMLElement): void {
  moving.get(area)?.stop();
  moving.delete(area);
}

/** Moves a page on the settle spring, and leaves it at rest when it gets there. */
function glide(area: HTMLElement, keyframes: Record<string, number[]>): void {
  halt(area);
  const slide = animate(area, keyframes, springs.settle);
  moving.set(area, slide);
  void slide.then(() => {
    if (moving.get(area) !== slide) return;
    moving.delete(area);
    rest(area);
  });
}

/** A page reached by a swipe or a tab comes in from the side it was reached from, on the settle
 *  spring; under reduced motion it is simply there. */
export function slideIn(area: HTMLElement, way: Way): void {
  if (reducedMotion()) return;
  const from = area.getBoundingClientRect().width * gesture.arrive * (way === "next" ? 1 : -1);
  glide(area, { x: [from, 0], opacity: [0.5, 1] });
}

/** A swipe up that starts on the element (the tab bar) calls `open`. */
export function swipeUp(open: () => void): Attachment<HTMLElement> {
  return (element) => {
    let start: { x: number; y: number } | undefined;
    const down = (event: TouchEvent) => {
      const touch = event.touches[0];
      start = event.touches.length === 1 && touch ? { x: touch.clientX, y: touch.clientY } : undefined;
    };
    const up = (event: TouchEvent) => {
      const touch = event.changedTouches[0];
      const begun = start;
      start = undefined;
      if (begun && touch && swipesUp(touch.clientX - begun.x, touch.clientY - begun.y)) open();
    };
    element.addEventListener("touchstart", down, { passive: true });
    element.addEventListener("touchend", up);
    return () => {
      element.removeEventListener("touchstart", down);
      element.removeEventListener("touchend", up);
    };
  };
}
