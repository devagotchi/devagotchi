// How ColdLight's surfaces answer a hand (ui.md U18), as Svelte attachments every component
// shares, so a button, a card that can be picked up and a node on a map all move alike:
// - `physics(feel)`: it rises under a pointer, sinks and gives a little when pressed, and springs
//   back when let go (Motion's hover and press gestures, which also answer Enter and Space on a
//   focused element, and its springs from springs.ts);
// - `sheen()`: a soft highlight that follows the pointer across the surface: it sets `--sheen-x`
//   and `--sheen-y` where the pointer is, and `--sheen` while it is over the surface, to the
//   colour the component names in `--sheen-color` (on a fill, `color.effect.sheen-on-fill`) or else the
//   `color.effect.sheen` token; the component paints `radial-gradient(circle at var(--sheen-x, 50%)
//   var(--sheen-y, 50%), var(--sheen, transparent), transparent 60%)`, clear until then;
// - `arrive(step)`: a surface that appears settles into place on the settle spring.
// Under reduced motion none attaches: the surface only changes colour and shadow, as its CSS says.

import { animate, hover, press } from "motion";
import type { Attachment } from "svelte/attachments";
import { tokens } from "../tokens/build/tokens.ts";
import { springs } from "../tokens/build/springs.ts";
import { reducedMotion, type Spring } from "./springs.ts";

/** How far a surface rises and sinks, in pixels, and how much it gives when pressed. */
interface Feel {
  readonly lift: number;
  readonly sink: number;
  readonly squash: number;
}

export const feels = {
  /** A control: a button, a menu item. One hairline up, two down, a slight give. */
  control: { lift: 1, sink: 2, squash: 0.98 },
  /** A surface that can be picked up: a card that opens, a node on a map. */
  surface: { lift: 3, sink: 1, squash: 0.99 },
} as const satisfies Record<string, Feel>;

export type FeelName = keyof typeof feels;

/** Pressing does nothing on a control that is disabled or busy, so it does not move either. */
const STILL = ":disabled, [aria-disabled='true'], [aria-busy='true']";

export function physics(feel: FeelName = "control"): Attachment<HTMLElement> {
  return (element) => {
    if (reducedMotion()) return;
    const { lift, sink, squash } = feels[feel];
    let over = false;
    const go = (y: number, scale: number, spring: Spring) => {
      animate(element, { y, scale }, spring);
    };
    const stopHover = hover(element, () => {
      if (element.matches(STILL)) return;
      over = true;
      go(-lift, 1, springs.lift);
      return () => {
        over = false;
        go(0, 1, springs.release);
      };
    });
    const stopPress = press(element, () => {
      if (element.matches(STILL)) return;
      go(sink, squash, springs.press);
      return () => go(over ? -lift : 0, 1, springs.release);
    });
    return () => {
      stopHover();
      stopPress();
    };
  };
}

/** A surface that appears settles into place: it grows the last little way in on the settle spring
 *  and comes in from clear, `step` places after the first of a group. */
export function arrive(step = 0): Attachment<HTMLElement> {
  return (element) => {
    if (reducedMotion()) return;
    animate(element, { opacity: [0, 1], scale: [0.96, 1] }, { ...springs.settle, delay: step * 0.04 });
  };
}

export function sheen(): Attachment<HTMLElement> {
  return (element) => {
    if (reducedMotion()) return;
    const move = (event: PointerEvent) => {
      // A finger covers the spot it would light; only a mouse or a pen shows it.
      if (event.pointerType === "touch") return;
      const box = element.getBoundingClientRect();
      if (box.width === 0 || box.height === 0) return;
      element.style.setProperty("--sheen-x", `${((event.clientX - box.left) / box.width) * 100}%`);
      element.style.setProperty("--sheen-y", `${((event.clientY - box.top) / box.height) * 100}%`);
      element.style.setProperty("--sheen", `var(--sheen-color, ${tokens["color.effect.sheen"]})`);
    };
    const leave = () => {
      element.style.removeProperty("--sheen");
    };
    element.addEventListener("pointermove", move);
    element.addEventListener("pointerleave", leave);
    return () => {
      element.removeEventListener("pointermove", move);
      element.removeEventListener("pointerleave", leave);
      element.style.removeProperty("--sheen");
    };
  };
}
