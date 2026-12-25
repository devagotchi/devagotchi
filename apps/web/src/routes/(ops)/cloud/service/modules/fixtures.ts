// The answers Service › Modules' stories and tests show, typed against the generated modules types.
// Shaped as `apps/hub/src/engine/modules/service.rs` writes them.

import { ApiError } from "../../../../../api/call.ts";
import type { ModulesAnswer, ModuleView } from "../../../../../api/generated/modules.ts";

export const connections: ModuleView = {
  key: "connections",
  title: "Connections",
  holds: "Outside services people connect (email, payments, code hosts, AI APIs), which their agents and apps call through the hub without ever seeing a key.",
  edition: false,
  on: true,
  switch: "connections.on",
  custom_rules: false,
  health: { condition: "working", note: "" },
  screens: [
    { audience: "ops", title: "Vaultix", path: "/admin#vaultix" },
    { audience: "customer", title: "Connections", path: "/connections" },
  ],
  endpoints: ["connections_list", "connections_add", "connections_remove", "connections_call"],
  tools: ["connections", "connection_add", "connection_call", "email_send"],
  tables: ["connector_keys"],
};

/** A module an edition adds: always on, with no check of its own. */
const billing: ModuleView = {
  key: "billing",
  title: "Billing",
  holds: "Plans people pay for, their invoices and their payment methods.",
  edition: true,
  on: true,
  switch: null,
  custom_rules: false,
  health: { condition: "not_checked", note: "" },
  screens: [],
  endpoints: [],
  tools: [],
  tables: ["billing_customers"],
};

export const working: ModulesAnswer = { modules: [connections, billing], can_change: true };
export const readOnly: ModulesAnswer = { modules: [connections], can_change: false };
export const turnedOff: ModulesAnswer = { modules: [{ ...connections, on: false }], can_change: true };
export const byRules: ModulesAnswer = { modules: [{ ...connections, custom_rules: true }], can_change: true };
export const failing: ModulesAnswer = {
  modules: [
    {
      ...connections,
      health: { condition: "failing", note: "The hub could not read its connections from its database. Service › Errors has the cause." },
    },
  ],
  can_change: true,
};
export const none: ModulesAnswer = { modules: [], can_change: true };

export const refused = new ApiError("not_permitted", "Your role does not include service:read. Nothing was changed.", "/cloud", 403);
export const unsaved = new ApiError("issuer_unavailable", "The hub could not reach its store.", "Try again in a moment.", 503);
