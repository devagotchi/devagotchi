// Modules' state: reading, refused, or shown with the engine's modules, while one is turned off or
// on and what that came to.
import type { ApiError } from "../../../../../api/call.ts";
import type { Rule } from "../../../../../api/generated/flags.ts";
import type { ModulesAnswer } from "../../../../../api/generated/modules.ts";

export type Outcome = { kind: "done"; title: string; on: boolean } | { kind: "refused"; error: ApiError };

export type ModulesState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; answer: ModulesAnswer; changing?: string; outcome?: Outcome };

/** The switch's flag for everyone: off is one rule, on is what it ships with. */
export const rulesFor = (on: boolean): Rule[] => (on ? [] : [{ when: [], value: false }]);
