// How often the add-a-machine screen asks the hub where the machine is: soon at first, then less
// often each time nothing changed, never more seldom than `slowest`; back to `first` when it
// moves on. Each ask makes the hub probe the machine's broker (up to 2 seconds), so the screen
// never asks faster than `first`. How long it waits at all is the engine's: the line's
// `expires_at`, and the same span again once the machine has joined.

export const pacing = {
  firstMs: 2_000,
  factor: 1.5,
  slowestMs: 15_000,
} as const;

/** The wait before the next ask, after waiting `lastMs` and seeing nothing change. */
export function slower(lastMs: number): number {
  return Math.min(pacing.slowestMs, Math.round(lastMs * pacing.factor));
}
