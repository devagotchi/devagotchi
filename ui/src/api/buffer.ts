// The browser's own buffer (dev build and diagnostics, section 3): each call to the hub with
// its status and time, and the page's errors, in memory only, cleared on reload. A diagnostics
// export sends it as `client.jsonl`, where the hub redacts it with everything else.

/** The most entries kept; the oldest goes first. */
export const KEPT = 200;

const entries: string[] = [];

/** Keep one entry, stamped with the time, as one JSON line. */
export function remember(entry: Record<string, unknown>): void {
  entries.push(JSON.stringify({ ts: new Date().toISOString(), ...entry }));
  if (entries.length > KEPT) entries.shift();
}

/** Every entry kept, oldest first. */
export function buffered(): string[] {
  return [...entries];
}
