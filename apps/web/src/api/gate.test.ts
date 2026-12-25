import { describe, expect, it } from "vitest";
import { ApiError } from "./call.ts";
import { gateOf } from "./gate.ts";
import { GATE_CODES, NOT_AVAILABLE, TURNED_OFF } from "./generated/gates.ts";

describe("gateOf", () => {
  it("names the gate an engine's refusal is, from the codes it declares", () => {
    expect(gateOf(new ApiError(NOT_AVAILABLE, "Not yet.", "Nothing to do.", 404))).toBe("not_available");
    expect(gateOf(new ApiError(TURNED_OFF, "Off for now.", undefined, 503))).toBe("turned_off");
    expect(GATE_CODES).toEqual(["not_available", "turned_off", "not_in_plan", "plan_limit"]);
  });

  it("is nothing for a failure or no error at all", () => {
    expect(gateOf(new ApiError("issuer_unavailable", "Try again.", undefined, 503))).toBeUndefined();
    expect(gateOf(new ApiError("not_found", "Nothing here.", "/", 404))).toBeUndefined();
    expect(gateOf(undefined)).toBeUndefined();
  });
});
