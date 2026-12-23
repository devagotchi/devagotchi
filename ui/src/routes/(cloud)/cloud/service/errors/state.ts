// Errors' state: reading, refused, or shown with the engine's answer.
import type { ApiError } from "../../../../../api/call.ts";
import type { ErrorsAnswer } from "../../../../../api/generated/observe.ts";

export type ErrorsState = { kind: "loading" } | { kind: "refused"; error: ApiError } | { kind: "shown"; answer: ErrorsAnswer };
