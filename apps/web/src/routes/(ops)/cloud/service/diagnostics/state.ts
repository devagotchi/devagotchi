// Diagnostics' state: reading, refused, or shown with the engine's levels, while a change is made
// and what the last change came to.
import type { ApiError } from "../../../../../api/call.ts";
import type { LevelsAnswer } from "../../../../../api/generated/observe.ts";

export type Outcome = { kind: "done"; recorded: string } | { kind: "refused"; error: ApiError };

export type DiagnosticsState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; levels: LevelsAnswer; changing?: boolean; outcome?: Outcome };
