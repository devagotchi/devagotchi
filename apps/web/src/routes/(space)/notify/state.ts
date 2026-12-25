// The notifications page's states: reading, refused, or shown with where this device is. Where
// it is comes from two answers: the hub's (notify_push_get: whether it notifies, its key, how
// many of the person's devices it notifies) and the browser's (src/api/push.ts: whether it can,
// and whether it is on, off or blocked).

import type { ApiError } from "../../../api/call.ts";
import type { PushAnswer } from "../../../api/generated/notify.ts";
import type { Position, Support } from "../../../api/push.ts";
import type { PushOptInState } from "#coldlight/patterns/PushOptIn/PushOptIn.variants.ts";

export type NotifyState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; device: PushOptInState; /** The key a browser subscribes with; null when the hub sends none. */ key: string | null };

/** Where this device is, from the hub's answer and the browser's. A device that cannot is told
 *  why before anything else: the hub first, then the browser. */
export function deviceOf(hub: PushAnswer, support: Support, position: Position | undefined): PushOptInState {
  if (!hub.available || !hub.public_key) return { kind: "cannot", why: "hub" };
  if (support !== "ready") return { kind: "cannot", why: support === "home-screen" ? "home-screen" : "browser" };
  return { kind: position ?? "off", phones: hub.phones };
}
