// Settings › Sign-up fields' state: reading, refused, or shown with a save going on, just done or
// refused; and the person's unsaved edits over the engine's table: what each cell asks with them,
// what a form asks for each row, and the changes to review. The table, the locks and what each
// cell asks now are the engine's (`identity_fields_get`).
import type { ApiError } from "../../../../../api/call.ts";
import type { AccountField, Ask, FieldCell, FieldChange, FieldsAnswer, FieldsChange, FieldsRow } from "../../../../../api/generated/identity.ts";
import { content as t } from "./content.ts";

export type FieldsState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | {
      kind: "shown";
      answer: FieldsAnswer;
      /** A save is going on. */
      saving?: boolean;
      /** How many changes were just saved. */
      saved?: number;
      /** Why the last save was refused. */
      error?: ApiError;
    };

/** The fields in the order every form asks them. */
export const FIELDS: AccountField[] = ["first_name", "last_name", "username", "email", "age"];

/** A row's own id: its kind, and its plan when it has one. */
export const rowKey = (row: Pick<FieldsRow, "kind" | "plan">) => (row.plan ? `${row.kind}:${row.plan}` : row.kind);

/** A cell's id in the edits: its row's, then its field. */
export const cellKey = (row: Pick<FieldsRow, "kind" | "plan">, field: AccountField) => `${rowKey(row)}/${field}`;

/** The person's edits, by cell: what the cell is set to (`null`: a plan's cell as every customer's). */
export type Edits = Record<string, Ask | null>;

/** A row's name in words. */
export function rowText(row: Pick<FieldsRow, "kind" | "plan" | "plan_name">): string {
  if (row.kind === "staff") return t.rows.staff;
  return row.plan ? t.rows.plan(row.plan_name ?? row.plan) : t.rows.customers;
}

export const fieldText = (field: AccountField) => t.fields[field] ?? field;

export const askText = (ask: Ask) => t.asks[ask] ?? ask;

/** The row's cell of `field`. */
export const cellOf = (row: FieldsRow, field: AccountField): FieldCell | undefined => row.cells.find((cell) => cell.field === field);

/** What `row`'s cell of `field` is set to with the edits: the edit, else what the engine keeps. */
export function setTo(row: FieldsRow, field: AccountField, edits: Edits): Ask | null {
  const key = cellKey(row, field);
  if (key in edits) return edits[key] ?? null;
  return cellOf(row, field)?.ask ?? null;
}

/** What `row` asks of `field` with the edits: a locked cell what the engine says, a plan's cell set
 * to nothing what every customer is asked. */
export function asksWith(answer: FieldsAnswer, row: FieldsRow, field: AccountField, edits: Edits): Ask {
  const cell = cellOf(row, field);
  if (!cell) return "not_asked";
  if (cell.locked) return cell.asks;
  const own = setTo(row, field, edits);
  if (own !== null) return own;
  const customers = answer.rows.find((each) => each.kind === "customer" && !each.plan);
  return customers && customers !== row ? asksWith(answer, customers, field, edits) : cell.asks;
}

/** The changes the edits make, in the table's order: each cell set to something it was not. */
export function changesOf(answer: FieldsAnswer, edits: Edits): FieldChange[] {
  return answer.rows.flatMap((row) =>
    FIELDS.flatMap((field) => {
      const cell = cellOf(row, field);
      const key = cellKey(row, field);
      if (!cell || cell.locked || !(key in edits) || (edits[key] ?? null) === cell.ask) return [];
      return [{ kind: row.kind, plan: row.plan, field, ask: edits[key] ?? null }];
    }),
  );
}

/** A cell's setting in words: what it asks, or a plan's as every customer's. */
export const settingText = (ask: Ask | null) => (ask === null ? t.asEveryCustomer : askText(ask));

/** A change in a line, for the review: the row, the field, before and after. */
export function changeText(answer: FieldsAnswer, change: FieldChange): string {
  const row = answer.rows.find((each) => each.kind === change.kind && (each.plan ?? null) === (change.plan ?? null));
  const before = row ? (cellOf(row, change.field)?.ask ?? null) : null;
  return t.confirm.line(row ? rowText(row) : change.kind, fieldText(change.field), settingText(before), settingText(change.ask ?? null));
}

/** A change the chain recorded, in a line. */
export function historyText(answer: FieldsAnswer, change: FieldsChange): string {
  const row = answer.rows.find((each) => each.kind === change.kind && (each.plan ?? null) === (change.plan ?? null));
  const name = row ? rowText(row) : rowText({ kind: change.kind, plan: change.plan, plan_name: null });
  return t.history.line(name, fieldText(change.field), settingText(change.ask));
}

/** What the sign-up form asks a row's accounts with the edits: each field asked, required or
 * optional, and the fields not asked. */
export function formOf(answer: FieldsAnswer, row: FieldsRow, edits: Edits) {
  const asks = FIELDS.map((field) => ({ field, ask: asksWith(answer, row, field, edits) }));
  return {
    asked: asks.filter((each) => each.ask !== "not_asked"),
    hidden: asks.filter((each) => each.ask === "not_asked").map((each) => each.field),
  };
}
