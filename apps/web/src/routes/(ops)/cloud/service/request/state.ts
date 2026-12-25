// A request's state: waiting for an id, reading, refused, or shown with the engine's trace.
import type { ApiError } from "../../../../../api/call.ts";
import type { RequestAnswer } from "../../../../../api/generated/observe.ts";

export type RequestState =
  | { kind: "asking" }
  | { kind: "loading"; id: string }
  | { kind: "refused"; id: string; error: ApiError }
  | { kind: "shown"; answer: RequestAnswer };
