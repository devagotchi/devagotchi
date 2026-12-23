// How ColdLight's springs are used (ui.md U18, ADR 0015 point 4). The springs themselves are tokens:
// each role's is written once in tokens/composite/motion.tokens.json (how long its move looks,
// visualDuration in seconds, and how far it overshoots, bounce from 0 to 1) and built into
// tokens/build/springs.ts for Motion and into a CSS `linear()` easing (`var(--cl-spring-<role>)`
// over `var(--cl-spring-<role>-duration)`), so a gesture and a transition move alike. A component
// picks a role, never numbers of its own.

/** A spring for Motion's `animate`: one role's feel. */
export interface Spring {
  readonly type: "spring";
  readonly visualDuration: number;
  readonly bounce: number;
}

/** How long the words wait after the surface moves before they follow it, in seconds: the beat
 *  between the two layers (the CSS's `duration.follow` for colours). */
export const FOLLOW = 0.04;

/** Whether the person asked for less motion: then nothing moves, it only changes. */
export function reducedMotion(): boolean {
  return typeof window !== "undefined" && typeof window.matchMedia === "function" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}
