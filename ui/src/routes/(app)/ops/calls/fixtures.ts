// The answers the /ops/calls screen's stories and tests show, typed against the generated ops
// types: a change to the Rust shape stops these from compiling. Shaped as
// `engine/hub/src/ops/diagnostics/http.rs` writes them; the calls are the token page's.

import { ApiError } from "../../../../api/call.ts";
import type { DevStats, DiagnosticsMade } from "../../../../api/generated/ops.ts";

export { tokens } from "../tokens/fixtures.ts";

/** A main build with dev stats off. */
export const off: DevStats = { on: false, until: null, by_staff: false, hours: 24, build: "main-ad179b5", channel: "main" };

/** The same, switched on until tomorrow. */
export const on: DevStats = { ...off, on: true, until: "2026-12-03T10:15:02.118Z" };

/** Turned on for them by someone who helps run the hub (support's level 2, for a time). */
export const bySupport: DevStats = { ...on, by_staff: true };

/** A release build. */
export const release: DevStats = { ...off, build: "0.1.0", channel: "release" };

/** A bundle made: three secrets redacted, nothing dropped. The zip's bytes are a stand-in. */
export const made: DiagnosticsMade = {
  id: "d-4f0c2a9e71b3c6aa",
  name: "devagotchi-diag-main-ad179b5-20261202T101502Z.zip",
  bytes: 48_213,
  redacted: 3,
  dropped_lines: 0,
  zip_base64: "UEsFBgAAAAAAAAAAAAAAAAAAAAAAAA==",
};

/** The browser is not signed in: `next` is the hub's sign-in page. */
export const signedOut = new ApiError(
  "sign_in_required",
  "Sign in to see what your AI calls cost.",
  "/auth/login?return_to=%2Fops%2Fcalls",
  401,
);

/** The export failed: `next` is words. */
export const exportFailed = new ApiError(
  "export_failed",
  "The bundle could not be made: the hub's log could not be read.",
  "Try again; if it fails again, run `devagotchi diag export` on the hub's host.",
  500,
);
