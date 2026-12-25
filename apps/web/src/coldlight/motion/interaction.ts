// How a control answers a hand, layer by layer and phase by phase (ui.md U18), named so a screen
// picks one by what its control is for. A control has four layers:
//   label    the words;
//   icon     the drawing beside them;
//   surface  the body: its fill, edge and shadow;
//   wave     the light that spreads through the surface from where it is pressed.
// and three phases:
//   hover (or keyboard focus)  the label lights, then the icon (one `duration.follow` later),
//                              then the surface rises, and the words float a little higher on
//                              their own spring, a beat later: two layers, not one;
//   press                      the surface sinks and gives, the words go down less, at once, and
//                              the wave spreads from the pointer (from the middle for a key);
//   release                    the surface springs back on the interaction's own spring, and the
//                              words settle after it on theirs.
// Only the surface ever scales: words move by whole pixels and never shrink, so they stay crisp.
// Under reduced motion nothing moves; the colours still change, with no delay.

import { animate, hover } from "motion";
import type { Attachment } from "svelte/attachments";
import { springs } from "../tokens/build/springs.ts";
import { FOLLOW, reducedMotion, type Spring } from "./springs.ts";

interface Interaction {
  /** What it is for, in a sentence: the catalog shows it. */
  readonly purpose: string;
  /** Pixels the surface rises under a pointer, and sinks when pressed. */
  readonly lift: number;
  readonly sink: number;
  /** How much the surface (only) gives when pressed. */
  readonly squash: number;
  /** Whether the wave spreads when pressed. */
  readonly wave: boolean;
  /** How it comes back when let go. */
  readonly release: Spring;
  /** The words' own physics, in whole pixels: how far they float above the rising surface, and
   *  how much less than the surface they sink when pressed; and the spring they settle on. */
  readonly words: { readonly float: number; readonly hold: number; readonly spring: Spring };
}

export const interactions = {
  tap: {
    purpose: "An ordinary action beside others: it lights, sinks a little and spreads a soft wave.",
    lift: 1,
    sink: 2,
    squash: 0.98,
    wave: true,
    release: springs.release,
    words: { float: 1, hold: 1, spring: springs.float },
  },
  commit: {
    purpose: "The one action a screen is for: its icon steps forward, it sinks deeper and a bright wave runs through its fill.",
    lift: 1,
    sink: 2,
    squash: 0.96,
    wave: true,
    release: springs.release,
    words: { float: 1, hold: 1, spring: springs.float },
  },
  go: {
    purpose: "Going somewhere (next, open, back): the label is underlined and the arrow slides on; it barely sinks.",
    lift: 0,
    sink: 1,
    squash: 1,
    wave: false,
    release: springs.lift,
    words: { float: 0, hold: 0, spring: springs.lift },
  },
  toggle: {
    purpose: "Turning something on or off: the wave fills the surface in the on colour, and the surface settles.",
    lift: 1,
    sink: 2,
    squash: 0.98,
    wave: true,
    release: springs.settle,
    words: { float: 1, hold: 1, spring: springs.float },
  },
  caution: {
    purpose: "Something that destroys or refuses: it lights in danger, does not rise, and comes back without bouncing.",
    lift: 0,
    sink: 1,
    squash: 0.99,
    wave: true,
    release: springs.press,
    words: { float: 0, hold: 0, spring: springs.press },
  },
} as const satisfies Record<string, Interaction>;

export type InteractionName = keyof typeof interactions;

/** The layers a control marks with `data-layer`, which `interaction()` moves. */
export const LAYER = { surface: "surface", wave: "wave", content: "content" } as const;

const STILL = ":disabled, [aria-disabled='true'], [aria-busy='true']";

/** Where a press starts, in the surface's own coordinates: the pointer, or the middle for a key. */
function origin(box: DOMRect, x?: number, y?: number): { x: number; y: number } {
  const inside = x !== undefined && y !== undefined && x >= box.left && x <= box.right && y >= box.top && y <= box.bottom;
  return inside ? { x: x - box.left, y: y - box.top } : { x: box.width / 2, y: box.height / 2 };
}

/** The wave's circle: centred on the press, just reaching the surface's farthest corner. */
export function waveCircle(box: { width: number; height: number }, at: { x: number; y: number }) {
  const radius = Math.max(
    Math.hypot(at.x, at.y),
    Math.hypot(box.width - at.x, at.y),
    Math.hypot(at.x, box.height - at.y),
    Math.hypot(box.width - at.x, box.height - at.y),
  );
  return { left: at.x - radius, top: at.y - radius, size: radius * 2 };
}

export function interaction(name: InteractionName): Attachment<HTMLElement> {
  return (control) => {
    if (reducedMotion()) return;
    const kind = interactions[name];
    const layer = (which: string) => control.querySelector<HTMLElement>(`[data-layer="${which}"]`);
    const surface = layer(LAYER.surface);
    const content = layer(LAYER.content);
    const wave = layer(LAYER.wave);
    if (!surface || !content) return;

    let over = false;
    let pressing = false;
    const rest = () => (over ? -kind.lift : 0);
    const words = kind.words;
    /** The surface to `y`; the words to their own place over it, a beat later unless pressed. */
    const move = (y: number, scale: number, spring: Spring, pressed = false) => {
      animate(surface, { y, scale }, spring);
      const above = pressed ? y - words.hold : y < 0 ? y - words.float : y;
      animate(content, { y: above }, pressed ? spring : { ...words.spring, delay: FOLLOW });
    };

    const stopHover = hover(control, () => {
      if (control.matches(STILL)) return;
      over = true;
      if (!pressing) move(-kind.lift, 1, springs.lift);
      return () => {
        over = false;
        if (!pressing) move(0, 1, springs.release);
      };
    });

    const start = (x?: number, y?: number) => {
      if (pressing || control.matches(STILL)) return;
      pressing = true;
      move(kind.sink, kind.squash, springs.press, true);
      if (kind.wave && wave) {
        const box = surface.getBoundingClientRect();
        const circle = waveCircle(box, origin(box, x, y));
        wave.style.left = `${circle.left}px`;
        wave.style.top = `${circle.top}px`;
        wave.style.width = `${circle.size}px`;
        wave.style.height = `${circle.size}px`;
        // A flash where it is pressed that settles to half while it is held, so the words on it
        // keep their contrast.
        animate(wave, { scale: [0, 1], opacity: [1, 0.5] }, springs.settle);
      }
    };
    const end = () => {
      if (!pressing) return;
      pressing = false;
      move(rest(), 1, kind.release);
      if (kind.wave && wave) animate(wave, { opacity: 0 }, springs.settle);
    };

    const pointerDown = (event: PointerEvent) => {
      if (event.button !== 0) return;
      start(event.clientX, event.clientY);
    };
    // Enter and Space press a button; a held key repeats, which is not a new press.
    const keyDown = (event: KeyboardEvent) => {
      if ((event.key === "Enter" || event.key === " ") && !event.repeat) start();
    };
    const keyUp = (event: KeyboardEvent) => {
      if (event.key === "Enter" || event.key === " ") end();
    };
    const listeners: Array<[string, EventListener]> = [
      ["pointerdown", pointerDown as EventListener],
      ["pointerup", end],
      ["pointercancel", end],
      ["pointerleave", end],
      ["keydown", keyDown as EventListener],
      ["keyup", keyUp as EventListener],
      ["blur", end],
    ];
    for (const [type, listener] of listeners) control.addEventListener(type, listener);
    return () => {
      stopHover();
      for (const [type, listener] of listeners) control.removeEventListener(type, listener);
    };
  };
}
