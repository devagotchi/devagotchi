// Where each setup step's button goes, by the step the engine names (tenancy_service_get's
// `setup`): a page of the hub's, or a guide the Setup page opens. Which steps there are, whether
// each is ready and how far the setup has come are the engine's (ADR 0027 point 2); this says only
// where a step's button leads.

import type { SetupStepId } from "../../../api/generated/tenancy.ts";
import { content } from "./content.ts";

/** A guide the Setup page opens in a dialog: the exact steps, and the address or command to copy. */
export type SetupGuide = "mail" | "google" | "github" | "search";

/** Where a step's button goes: a page, or a guide. */
export type SetupGo = { page: string } | { guide: SetupGuide };

/** Each step's button, by its id. */
export const setupGo: Record<SetupStepId, SetupGo> = {
  ownership: { page: content.paths.staff },
  // Its own hosts come from the installer (the guide); once it has them, the DNS screen keeps their records.
  domain: { page: content.paths.domains },
  mail: { guide: "mail" },
  google: { guide: "google" },
  github: { guide: "github" },
  search: { guide: "search" },
  sign_up: { page: content.paths.signups },
  plans: { page: content.paths.plans },
  payments: { page: content.paths.payments },
  staff: { page: content.paths.staff },
};
