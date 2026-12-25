// The answers the operator console's stories and tests show, typed against the generated
// tenancy types: a change to the Rust shape stops these from compiling. They are shaped as
// `apps/hub/src/commercial/tenancy/console/http.rs` writes them, with made-up customers.

import { ApiError } from "../../../api/call.ts";
import type {
  ConsoleAnswer,
  CustomerRow,
  PlanChoice,
  PlansAnswer,
  ServiceAnswer,
  SetupState,
  SetupStepId,
  UsageAnswer,
  UsageTotals,
} from "../../../api/generated/tenancy.ts";

const plans: PlanChoice[] = [
  { id: "free", name: "Free", default: true },
  { id: "pro", name: "Pro", default: false },
];

/** Someone whose Claude made their account this morning, waiting to be let in. */
export const waiting: CustomerRow = {
  tenant: "t-6a1f0c2e-0d4b-4f3a-9a51-6c0b9e4f2d11",
  waiting: true,
  since: 1796990400,
  plan: null,
  basis: "standard",
  cohort: "",
  ends_at: null,
  secured: false,
  sign_ins: [],
  made_by: "Claude",
  last_active: 1796994000,
  clients: 1,
  hosts: ["quiet-river-42.hub.example.org"],
  name: "Grace Hopper",
  username: "grace",
  email: "grace@example.com",
};

/** A friend, comped on Pro until the end of January. */
export const comped: CustomerRow = {
  tenant: "t-1b7d2e90-5c3a-4e1f-8b62-2f9a0c4d7e33",
  waiting: false,
  since: 1796380800,
  plan: "pro",
  basis: "comped",
  cohort: "friends",
  note: "Early-access pilot",
  ends_at: 1801353600,
  secured: true,
  sign_ins: ["google (sam@example.com)"],
  made_by: null,
  last_active: 1796990000,
  clients: 2,
  hosts: ["sam.hub.example.org"],
  name: "Sam Rivera",
  username: "sam",
  email: "sam@example.com",
};

/** The operator's console: one customer waiting, one comped. */
export const console: ConsoleAnswer = {
  can_change: true,
  sign_up: "early_access",
  customers: [waiting, comped],
  plans,
};

/** The same console as a staff member sees it: nothing to change. */
export const asStaff: ConsoleAnswer = {
  ...console,
  can_change: false,
  customers: [waiting, { ...comped, note: undefined }],
};

/** A hub nobody has joined yet, run by its operator alone. */
export const empty: ConsoleAnswer = {
  can_change: true,
  sign_up: "open",
  customers: [],
  plans,
};

/** Signed out or not on the staff: the engine answers as for an unknown page. */
export const notFound = new ApiError("not_found", "Nothing here.", "/", 404);

/** Staff whose role does not include the change they pressed. */
export const notPermitted = new ApiError(
  "not_permitted",
  "Your role does not include customers:manage. Nothing was changed.",
  "/cloud/customers/accounts",
  403,
);

const totals = (calls: number, errors: number): UsageTotals => ({
  calls,
  errors,
  argument_bytes: calls * 120,
  answer_bytes: calls * 900,
  tokens: calls * 300,
  duration_ms: calls * 140,
});

/** Thirty days of use: the comped customer busy, the waiting one not yet in. */
export const usage: UsageAnswer = {
  days: 30,
  ranges: [7, 30, 90],
  since: "2026-11-11",
  metered: true,
  total: totals(1240, 18),
  groups: [
    { plan: "pro", basis: "comped", cohort: "friends", tenants: 1, totals: totals(1180, 15) },
    { plan: "free", basis: "standard", cohort: "", tenants: 1, totals: totals(60, 3) },
  ],
  tenants: [
    { tenant: comped.tenant, plan: "pro", basis: "comped", cohort: "friends", ends: "2027-01-31", ended: false, totals: totals(1180, 15), top_tools: ["read_file", "operation_start"], last_day: "2026-12-10" },
    { tenant: waiting.tenant, plan: "free", basis: "standard", cohort: "", ends: null, ended: false, totals: totals(60, 3), top_tools: ["whoami"], last_day: "2026-12-09" },
  ],
  tools: [
    { tool: "read_file", tenants: 2, totals: totals(640, 2) },
    { tool: "operation_start", tenants: 1, totals: totals(420, 12) },
    { tool: "search_files", tenants: 1, totals: totals(180, 4) },
  ],
};

/** A hub that does not count calls. */
export const unmetered: UsageAnswer = { ...usage, metered: false, total: totals(0, 0), groups: [], tenants: [], tools: [] };

/** A setup guide as the engine answers it: each step's state in order, staff optional, and the
 * count it gives (`done` of `of`). */
const setup = (states: Array<[SetupStepId, SetupState]>, done: number, of: number) => ({
  steps: states.map(([id, state]) => ({ id, state, optional: id === "staff" })),
  done,
  of,
});

/** A service just claimed, on its app's name only: email and Google set up, the rest to do. */
export const freshService: ServiceAnswer = {
  build: "main-024fa12",
  channel: "main",
  public_url: "https://app.example.com",
  sign_in: [{ name: "google", label: "Google" }],
  google_callback: "https://app.example.com/auth/provider/google/callback",
  github_callback: "https://app.example.com/auth/provider/github/callback",
  site_url: "https://app.example.com",
  sitemap: "https://app.example.com/sitemap.xml",
  hosts: false,
  mail: true,
  sign_up: "open",
  sign_up_chosen: true,
  plans: 2,
  plans_saved: false,
  operators: 1,
  staff: 0,
  tenant_isolation: true,
  can_change: true,
  billing: false,
  setup: setup(
    [
      ["ownership", "ready"],
      ["domain", "to_do"],
      ["mail", "ready"],
      ["google", "ready"],
      ["github", "to_do"],
      ["search", "unchecked"],
      ["sign_up", "ready"],
      ["plans", "to_do"],
      ["staff", "to_do"],
    ],
    4,
    7,
  ),
};

/** The fresh service on an edition that takes payments: its setup has the payments step. */
export const payingService: ServiceAnswer = {
  ...freshService,
  billing: true,
  setup: { ...freshService.setup, steps: [...freshService.setup.steps.slice(0, -1), { id: "payments", state: "unchecked", optional: false }, ...freshService.setup.steps.slice(-1)] },
};

/** The same service on its own domain, with every sign-in and its plans set up. */
export const readyService: ServiceAnswer = {
  ...freshService,
  sign_in: [
    { name: "google", label: "Google" },
    { name: "github", label: "GitHub" },
  ],
  google_callback: "https://auth.example.com/auth/provider/google/callback",
  github_callback: "https://auth.example.com/auth/provider/github/callback",
  site_url: "https://example.com",
  sitemap: "https://example.com/sitemap.xml",
  hosts: true,
  plans_saved: true,
  staff: 1,
  setup: setup(
    [
      ["ownership", "ready"],
      ["domain", "ready"],
      ["mail", "ready"],
      ["google", "ready"],
      ["github", "ready"],
      ["search", "unchecked"],
      ["sign_up", "ready"],
      ["plans", "ready"],
      ["staff", "ready"],
    ],
    7,
    7,
  ),
};

/** The ready service with one of its hosts pointing elsewhere at its DNS provider: the domain's
 * step is to do again. */
export const readyElsewhere: ServiceAnswer = {
  ...readyService,
  setup: { ...readyService.setup, steps: readyService.setup.steps.map((step) => (step.id === "domain" ? { ...step, state: "to_do" } : step)), done: 6 },
};


/** The plans as the operator saved them: Free for everyone new, Pro with more of each. */
export const plansSaved: PlansAnswer = {
  plans: [
    { id: "free", name: "Free", price: "Free", default: true, limits: { projects: 1, machines: 2, clients: 1 }, features: ["One project", "Two machines"] },
    { id: "pro", name: "Pro", price: "$12 a month", default: false, limits: { projects: 10, machines: null, clients: 5 }, features: ["Ten projects", "Any number of machines", "Five AI apps at once"] },
  ],
  limit_keys: ["projects", "machines", "clients", "usernames", "domains"],
  saved: true,
  can_change: true,
};

/** A service whose plans are still the site file's, never saved here. */
export const plansFromSite: PlansAnswer = { ...plansSaved, saved: false };

/** The saved plans as a staff member sees them: nothing to change. */
export const plansAsStaff: PlansAnswer = { ...plansSaved, can_change: false };
