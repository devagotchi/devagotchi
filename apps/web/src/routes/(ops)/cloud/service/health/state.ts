// Health's state: reading, refused, or shown with the engine's answer.
import type { ApiError } from "../../../../../api/call.ts";
import type { HealthAnswer } from "../../../../../api/generated/observe.ts";

export type HealthState = { kind: "loading" } | { kind: "refused"; error: ApiError } | { kind: "shown"; answer: HealthAnswer };
