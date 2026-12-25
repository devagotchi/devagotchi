// A gate's refusal, told apart from a failure (ADR 0027 point 1). An endpoint behind a feature
// flag or an entitlement answers one of the codes the engine declares once (generated/gates.ts)
// after its permission's: a release flag off is `not_available`, an ops flag off `turned_off`, a
// plan without it `not_in_plan`, all of it used `plan_limit`. A page shows such an answer as a
// plain state with the engine's own words, never as something that went wrong, and never decides
// on its own what is on.

import type { ApiError } from "./call.ts";
import { GATE_CODES, type GateCode } from "./generated/gates.ts";

/** The gate `error` is the refusal of, or `undefined` when it is anything else. */
export function gateOf(error: ApiError | undefined): GateCode | undefined {
  return GATE_CODES.find((code) => code === error?.code);
}
