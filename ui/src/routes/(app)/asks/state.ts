// The asks' state: reading, refused, or shown with the engine's list.
import type { ApiError } from "../../../api/call.ts";
import type { AsksAnswer } from "../../../api/generated/input.ts";

export type AsksState = { kind: "loading" } | { kind: "refused"; error: ApiError } | { kind: "shown"; answer: AsksAnswer };
