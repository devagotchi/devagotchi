// Installs' state: reading, refused, or shown with the engine's answer.
import type { ApiError } from "../../../../../api/call.ts";
import type { InstallsAnswer } from "../../../../../api/generated/ops.ts";

export type InstallsState = { kind: "loading" } | { kind: "refused"; error: ApiError } | { kind: "shown"; answer: InstallsAnswer };
