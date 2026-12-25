// What Settings › Sign-up fields' endpoints answer, as recorded, typed against the generated client:
// the defaults (nothing changed), a plan with cells of its own and the changes on the chain, the
// same read only, and the refusals.

import { ApiError } from "../../../../../api/call.ts";
import type { AccountField, AccountKind, Ask, FieldCell, FieldsAnswer, FieldsRow, LockReason } from "../../../../../api/generated/identity.ts";

const FIELDS: AccountField[] = ["first_name", "last_name", "username", "email", "age"];

/** Why each field of `kind` is locked, as the engine says it. */
function lockOf(kind: AccountKind, field: AccountField): LockReason | null {
  if (field === "email") return "sign_in";
  if (field === "username") return "both_sign_in";
  return kind === "staff" && field === "age" ? "staff_no_age" : null;
}

/** A row: what each field is set to (`null` on a plan's row: as every customer's) and asks now. */
function row(kind: AccountKind, plan: [string, string] | null, age: number, set: Partial<Record<AccountField, Ask | null>>, asks: Partial<Record<AccountField, Ask>> = {}): FieldsRow {
  const cells: FieldCell[] = FIELDS.map((field) => {
    const locked = lockOf(kind, field);
    const fallback: Ask = kind === "staff" && field === "age" ? "not_asked" : "required";
    const own = field in set ? (set[field] ?? null) : plan ? null : fallback;
    return { field, ask: locked ? fallback : own, asks: locked ? fallback : (asks[field] ?? own ?? fallback), locked };
  });
  return { kind, plan: plan?.[0] ?? null, plan_name: plan?.[1] ?? null, age, cells };
}

/** Nothing changed: every customer asked everything, staff no age. */
const defaults: FieldsAnswer = {
  rows: [row("customer", null, 16, {}), row("customer", ["free", "Free"], 16, {}), row("customer", ["pro", "Pro"], 18, {}), row("staff", null, 18, {})],
  changes: [],
  can_change: true,
};

/** Every customer's last name asked as optional; on Pro no age and the first name not asked; staff's last name not asked. */
const changed: FieldsAnswer = {
  rows: [
    row("customer", null, 16, { last_name: "asked" }),
    row("customer", ["free", "Free"], 16, {}, { last_name: "asked" }),
    row("customer", ["pro", "Pro"], 18, { age: "not_asked", first_name: "not_asked" }, { last_name: "asked" }),
    row("staff", null, 18, { last_name: "not_asked" }),
  ],
  changes: [
    { at: "2026-12-25T15:20:00Z", by: "Jesse", you: true, kind: "customer", plan: "pro", field: "age", ask: "not_asked" },
    { at: "2026-12-25T15:20:00Z", by: "Jesse", you: true, kind: "customer", plan: "pro", field: "first_name", ask: "not_asked" },
    { at: "2026-12-24T09:05:00Z", by: "Grace Hopper", you: false, kind: "customer", plan: null, field: "last_name", ask: "asked" },
    { at: "2026-12-24T09:05:00Z", by: "Grace Hopper", you: false, kind: "staff", plan: null, field: "last_name", ask: "not_asked" },
  ],
  can_change: true,
};

export const fixtures = {
  defaults,
  changed,
  readOnly: { ...changed, can_change: false } satisfies FieldsAnswer,
  locked: new ApiError("field_locked", "The email is always required: password resets and welcome links go to it, and people sign in with it. Nothing was changed.", "/cloud/settings/fields", 400),
  notPermitted: new ApiError("not_permitted", "Your role does not include settings:manage. Nothing was changed.", "/cloud", 403),
  notFound: new ApiError("not_found", "Nothing here.", "/", 404),
  store: new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503),
};
