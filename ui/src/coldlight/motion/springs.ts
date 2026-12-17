// ColdLight's springs (ui.md U18): how a surface answers a hand. Motion's spring is set by how
// long the move should look (visualDuration, in seconds) and how far it overshoots (bounce, 0 for
// none to 1 for a lot), the way platform springs are. Each one is named for its role, so every
// control moves alike; a component picks a role, never numbers of its own.

/** A spring for Motion's `animate`: one role's feel. */
export interface Spring {
  readonly type: "spring";
  readonly visualDuration: number;
  readonly bounce: number;
}

export const springs = {
  /** Sinking under a finger or a click: at once, no overshoot (U18: within 120 ms). */
  press: { type: "spring", visualDuration: 0.12, bounce: 0 },
  /** Rising under a pointer: quick, with a touch of give. */
  lift: { type: "spring", visualDuration: 0.12, bounce: 0.2 },
  /** Coming back up when let go: a small overshoot, so it feels let go of rather than switched. */
  release: { type: "spring", visualDuration: 0.12, bounce: 0.4 },
  /** A larger surface coming to rest: a panel sliding in, a node dropped on the map. */
  settle: { type: "spring", visualDuration: 0.28, bounce: 0.15 },
} as const satisfies Record<string, Spring>;

export type SpringRole = keyof typeof springs;

/** Whether the person asked for less motion: then nothing moves, it only changes. */
export function reducedMotion(): boolean {
  return typeof window !== "undefined" && typeof window.matchMedia === "function" && window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}
