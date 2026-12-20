// The asks' state: reading, refused, or shown with the engine's list.
import type { ApiError } from "../../../api/call.ts";
import type { AsksAnswer } from "../../../api/generated/input.ts";
import type { PushAnswer } from "../../../api/generated/notify.ts";

export type AsksState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; answer: AsksAnswer; /** The person's notifications (notify_push_get), when read. */ push?: PushAnswer };

/** Whether to offer notifications: the hub sends them and tells none of the person's devices. */
export const untold = (push: PushAnswer | undefined) => push?.available === true && push.phones === 0;
