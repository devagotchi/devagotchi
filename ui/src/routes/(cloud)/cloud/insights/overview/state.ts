// Insights' state: reading, refused, or shown with the engine's answer.
import type { ApiError } from "../../../../../api/call.ts";
import type { InsightsAnswer } from "../../../../../api/generated/ops.ts";

export type InsightsState = { kind: "loading" } | { kind: "refused"; error: ApiError } | { kind: "shown"; answer: InsightsAnswer };
