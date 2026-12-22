// The states of Cloud Admin › Customers › Roles: reading the roles, refused, or shown with a change
// running, what the last one did, or why it was refused.

import type { ApiError } from "../../../../../api/call.ts";
import type { RolesAnswer } from "../../../../../api/generated/authz.ts";

/** A role as the editor drafts it. */
export interface RoleDraft {
  name: string;
  description: string;
  permissions: string[];
}

export type RolesState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | {
      kind: "shown";
      roles: RolesAnswer;
      /** What a change is doing now: `make`, or the role id it is about. */
      busy?: string;
      /** What the last change did (`made`, `changed`, `deleted`). */
      done?: "made" | "changed" | "deleted";
      /** Why the last change was not made. */
      error?: ApiError;
    };
