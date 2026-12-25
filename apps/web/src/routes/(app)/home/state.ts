// The home dashboard's state: reading the hub, refused, or shown with what was read. Each part
// is the engine's own answer: the person (identity_session_get), their machines (machines_list),
// what their AI did (ops_tokens_get), the AI apps they connected (identity_apps_list), and how
// each AI connects (connectors_list).

import type { ApiError } from "../../../api/call.ts";
import type { ConnectorsAnswer } from "../../../api/generated/client-catalog.ts";
import type { ConnectedApps, ProfileAnswer, PropagationAnswer, SessionAnswer } from "../../../api/generated/identity.ts";
import type { AsksAnswer } from "../../../api/generated/input.ts";
import type { MachinesAnswer } from "../../../api/generated/machines.ts";
import type { PushAnswer } from "../../../api/generated/notify.ts";
import type { TokensAnswer } from "../../../api/generated/ops.ts";

export type Dashboard = {
  session: SessionAnswer;
  machines: MachinesAnswer;
  activity: TokensAnswer;
  apps: ConnectedApps;
  /** Everything waiting for this person, from every place the hub asks (asks_list). */
  asks?: AsksAnswer;
  /** Their profile: while it has no username, Home asks them to finish their account. */
  profile?: ProfileAnswer;
  /** Their notifications (notify_push_get): how many of their devices the hub tells. */
  push?: PushAnswer;
  /** The one-time offer to make the same login on the suite's other apps
   * (identity_propagation_get): shown while `offered`. */
  propagation?: PropagationAnswer;
};

export type HomeState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; dashboard: Dashboard; /** When it was read, in ms. */ at: number };

/** The catalog of AI clients, read when the guide opens. */
export type CatalogState =
  | { kind: "closed" }
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; catalog: ConnectorsAnswer };

/** The steps of getting started, each done or not, from what the hub answered. Being told on a
 *  phone is a step only on a hub that sends notifications (undefined elsewhere). */
export type Steps = { connect: boolean; machine: boolean; run: boolean; phone?: boolean; service: boolean };

export function stepsOf(dashboard: Dashboard, machineTools: readonly string[]): Steps {
  const used = new Set(dashboard.activity.tools.map((tool) => tool.tool));
  return {
    connect: dashboard.apps.apps.length > 0 || dashboard.activity.calls > 0,
    machine: dashboard.machines.machines.some((machine) => machine.status !== "revoked"),
    run: machineTools.some((tool) => used.has(tool)),
    phone: dashboard.push?.available ? dashboard.push.phones > 0 : undefined,
    service: used.has("connection_call") || used.has("connections_call"),
  };
}

/** Whether every step that counts is done: the optional service is not one. */
export const setUp = (steps: Steps) => steps.connect && steps.machine && steps.run && steps.phone !== false;

/** The share of calls that succeeded, a whole percent; 100 with no calls. */
export const successRate = (calls: number, failed: number) => (calls === 0 ? 100 : Math.round(((calls - failed) / calls) * 100));

/** Each machine status as a badge tone. */
export const statusTone = (status: string) =>
  status === "online" ? "success" : status === "revoked" ? "danger" : status === "not_enrolled" ? "pending" : "warning";
