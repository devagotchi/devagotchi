// The one place the UI talks to the hub (ui.md U2). Every endpoint it can call is generated
// from the hub's Rust (`generated/<domain>.ts`, by devtool/api-codegen); `call` sends it and
// returns its typed answer, or throws an `ApiError` carrying the hub's refusal. Each call is
// remembered in the browser's own buffer (`buffer.ts`) with its status and time.

import { remember } from "./buffer.ts";
import type { EntitlementKey, FlagKey, Needs } from "./generated/access.ts";

/**
 * Who fills a field of an action's input: the hub (`known`), the AI (`ai`), the person when
 * asked (`ask`), or the person only, on the hub's own page (`secret`). A tool's input has one
 * per field, generated as `<endpoint>Fields`.
 */
export type FieldClass = "known" | "ai" | "ask" | "secret";

/**
 * How an AI may call an endpoint: as the MCP tool it also is (where it lives on screen is its
 * `anchor`; `scope` is the API-key scope it needs, `null` when no API key may call it and only
 * a person's own signed-in AI client does), only a person (`why` says why), or later (`why`
 * names the plan row that adds the tool).
 */
export type Ai =
  | { kind: "tool"; tool: string; scope: string | null; effect: "read" | "write" | "irreversible"; anchor: string }
  | { kind: "person_only"; why: string }
  | { kind: "later"; why: string };

/** One endpoint of the hub, as `devtool/api-codegen` generates it. */
export interface Endpoint<Input, Output> {
  name: string;
  method: "GET" | "POST" | "PUT" | "PATCH" | "DELETE";
  /** Under `/api/v1/`; a `{field}` segment is filled from the input's field of that name. */
  path: string;
  /** The refusal codes it answers with. */
  refusals: readonly string[];
  /** How an AI may call it. */
  ai: Ai;
  /** Who may call it, as the engine's access matrix decides (`generated/access.ts`); every core
   * endpoint says it, an edition's own endpoint as its own matrix does. */
  needs?: Needs;
  /** The feature flag it is behind (`<domain>.<name>`): off, it answers a gate's refusal (`gates.ts`). */
  flag?: FlagKey;
  /** What a plan must include for it: not included or all used, a gate's refusal. */
  entitlement?: EntitlementKey;
  /** Carries the types only; there is never a value here. */
  readonly __types?: { input: Input; output: Output };
}

/** A refusal: what happened (`code`, `message`) and what to do next, as the hub says it. */
export class ApiError extends Error {
  readonly code: string;
  readonly next: string | undefined;
  readonly status: number;

  constructor(code: string, message: string, next: string | undefined, status: number) {
    super(message);
    this.name = "ApiError";
    this.code = code;
    this.next = next;
    this.status = status;
  }
}

/** The codes `call` itself answers with, when the hub gave no refusal of its own. */
export const CALL_REFUSALS = {
  unreachable: "hub_unreachable",
  unreadable: "answer_unreadable",
} as const;

/** A GET's input fields that no `{field}` segment took, as its query string (`?a=1&b=2`). */
function query(path: string, input: unknown): string {
  if (input === undefined || input === null || typeof input !== "object") return "";
  const inPath = new Set([...path.matchAll(/\{(\w+)\}/g)].map((match) => match[1]));
  const params = new URLSearchParams();
  for (const [field, value] of Object.entries(input as Record<string, unknown>)) {
    if (!inPath.has(field) && value !== undefined && value !== null) params.append(field, String(value));
  }
  const text = params.toString();
  return text === "" ? "" : `?${text}`;
}

/** `path` with each `{field}` segment filled from the input's field of that name. */
export function fill(path: string, input: unknown): string {
  return path.replace(/\{(\w+)\}/g, (_, field: string) => {
    const value = (input as Record<string, unknown> | undefined)?.[field];
    if (value === undefined || value === null) {
      throw new ApiError("input_missing", `the input has no ${field} for ${path}`, undefined, 0);
    }
    return encodeURIComponent(String(value));
  });
}

interface Refusal {
  error?: { code?: unknown; message?: unknown; next?: unknown };
}

/**
 * Calls `endpoint` with `input` and returns its answer. `send` is the fetch to use: a load
 * function's `fetch` in a route, the browser's otherwise.
 */
export async function call<Input, Output>(
  endpoint: Endpoint<Input, Output>,
  input: Input,
  send: typeof fetch = fetch,
): Promise<Output> {
  const get = endpoint.method === "GET";
  const path = fill(endpoint.path, input) + (get ? query(endpoint.path, input) : "");
  const body = get || input === undefined ? undefined : JSON.stringify(input);
  const started = performance.now();
  const answered = (status: number, code?: string) =>
    remember({ kind: "call", name: endpoint.name, status, ms: Math.round(performance.now() - started), code });
  let response: Response;
  try {
    response = await send(path, {
      method: endpoint.method,
      headers: body === undefined ? { accept: "application/json" } : { accept: "application/json", "content-type": "application/json" },
      body,
      credentials: "same-origin",
    });
  } catch (cause) {
    answered(0, CALL_REFUSALS.unreachable);
    throw new ApiError(CALL_REFUSALS.unreachable, String(cause), undefined, 0);
  }
  let answer: unknown;
  try {
    answer = await response.json();
  } catch (cause) {
    answered(response.status, CALL_REFUSALS.unreadable);
    throw new ApiError(CALL_REFUSALS.unreadable, String(cause), undefined, response.status);
  }
  if (!response.ok) {
    const refusal = (answer as Refusal).error ?? {};
    answered(response.status, typeof refusal.code === "string" ? refusal.code : undefined);
    throw new ApiError(
      typeof refusal.code === "string" ? refusal.code : `http_${response.status}`,
      typeof refusal.message === "string" ? refusal.message : response.statusText,
      typeof refusal.next === "string" ? refusal.next : undefined,
      response.status,
    );
  }
  answered(response.status);
  return answer as Output;
}
