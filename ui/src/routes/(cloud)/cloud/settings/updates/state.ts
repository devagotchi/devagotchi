// Cloud Admin › Settings › Updates: its states (reading, refused, or shown with a change running,
// done or refused, and a re-read that failed), what the answer says in one line, the version a
// rollback returns to, and how often the page reads again while it is visible.

import type { ApiError } from "../../../../../api/call.ts";
import type { UpdateEvent, UpdatesAnswer } from "../../../../../api/generated/updates.ts";

/** What `updates_act` does once (`UpdatesAct.act`). */
export type UpdatesActName = "update_now" | "roll_back" | "backup_now";

/** Each change the screen sends: the channel (with its pinned version), holding updates, or an act. */
export type UpdatesChange = "channel" | "paused" | UpdatesActName;

export type UpdatesState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | {
      kind: "shown";
      answer: UpdatesAnswer;
      /** The change being sent now; every control waits until it is answered. */
      busy?: UpdatesChange;
      /** The last change the hub took. */
      done?: UpdatesChange;
      /** Why the last change was refused, beside the control that sent it. */
      error?: { change: UpdatesChange; error: ApiError };
      /** Reading again failed: what is shown is the last answer, as of its `server_now`. */
      stale?: ApiError;
    };

/** How often the page reads the answer again while it is visible: the updater runs every few
 * minutes and at once on a wish, so 15 seconds shows its work soon after it is done. */
export const REREAD_EVERY_MS = 15_000;

/** What the answer says, in the one line at the top, most pressing first. */
export type UpdatesStatus =
  | { kind: "elsewhere" }
  | { kind: "never" }
  | { kind: "stale"; since: number }
  | { kind: "rolled_back"; event: UpdateEvent }
  | { kind: "failed"; event: UpdateEvent }
  | { kind: "held" }
  | { kind: "newer" }
  | { kind: "current" };

export function statusOf(answer: UpdatesAnswer): UpdatesStatus {
  if (!answer.available) return { kind: "elsewhere" };
  if (answer.checked_at === null) return { kind: "never" };
  if (answer.updater_stale) return { kind: "stale", since: answer.checked_at };
  const last = answer.history[0];
  if (last?.outcome === "rolled_back") return { kind: "rolled_back", event: last };
  if (last?.outcome === "failed") return { kind: "failed", event: last };
  if (answer.paused) return { kind: "held" };
  if (answer.newest) return { kind: "newer" };
  return { kind: "current" };
}

/** The version a rollback returns to, as far as the history shows it: the newest deploy of an
 * image other than the one running and other than one a rollback undid (the updater never tries
 * those again). Undefined when the history does not reach it; the hub knows from its own log, and
 * refuses (`nothing_to_roll_back`) when there is none. */
export function previousVersion(answer: UpdatesAnswer): UpdateEvent | undefined {
  const { history } = answer;
  const undone = new Set(
    history.flatMap((event, at) => (event.outcome === "deployed" && event.digest !== null && history[at - 1]?.outcome === "rolled_back" ? [event.digest] : [])),
  );
  const running = answer.running?.digest;
  return history.find((event) => event.outcome === "deployed" && event.digest !== null && event.digest !== running && !undone.has(event.digest));
}

/** Runs `read` every `every` milliseconds while the page is visible, and at once when it becomes
 * visible again; the function it returns stops it. */
export function whileVisible(read: () => void, every: number, doc: Document = document): () => void {
  const tick = () => {
    if (doc.visibilityState === "visible") read();
  };
  const timer = setInterval(tick, every);
  doc.addEventListener("visibilitychange", tick);
  return () => {
    clearInterval(timer);
    doc.removeEventListener("visibilitychange", tick);
  };
}
