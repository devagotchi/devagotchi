// Watching an act as it runs (integration.md rule 8): the same endpoint `call` sends, asked for
// `text/event-stream`, answers a server-sent `step` event for each step as the hub takes it, then
// one `done` with the answer `call` would have returned, or one `refused` with the refusal and its
// status. `stream` hands each step to `onstep` as it arrives and returns the answer, or throws the
// refusal as an `ApiError`, exactly as `call` does. A refusal before the act starts (sign-in, the
// origin check, a permission) comes as plain JSON with its status, as for `call`.

import { remember } from "./buffer.ts";
import { ApiError, CALL_REFUSALS, fill, type Endpoint } from "./call.ts";

interface Refusal {
  error?: { code?: unknown; message?: unknown; next?: unknown };
  status?: unknown;
}

function refusalOf(answer: Refusal, status: number, fallback: string): ApiError {
  const refusal = answer.error ?? {};
  return new ApiError(
    typeof refusal.code === "string" ? refusal.code : `http_${status}`,
    typeof refusal.message === "string" ? refusal.message : fallback,
    typeof refusal.next === "string" ? refusal.next : undefined,
    typeof answer.status === "number" ? answer.status : status,
  );
}

/** One server-sent event: its name and its data. */
interface Event {
  name: string;
  data: string;
}

/** The events complete in `buffer`, and what is left of it (an event not yet finished). */
export function events(buffer: string): { complete: Event[]; rest: string } {
  const blocks = buffer.replace(/\r\n/g, "\n").split("\n\n");
  const rest = blocks.pop() ?? "";
  const complete: Event[] = [];
  for (const block of blocks) {
    let name = "message";
    const data: string[] = [];
    for (const line of block.split("\n")) {
      if (line.startsWith("event:")) name = line.slice(6).trim();
      else if (line.startsWith("data:")) data.push(line.slice(5).replace(/^ /, ""));
    }
    if (data.length > 0) complete.push({ name, data: data.join("\n") });
  }
  return { complete, rest };
}

/**
 * Sends `endpoint` with `input`, asking to watch it: each step goes to `onstep` as the hub takes
 * it, and the answer is returned once the hub has finished. `send` is the fetch to use.
 */
export async function stream<Input, Output, Step>(
  endpoint: Endpoint<Input, Output>,
  input: Input,
  onstep: (step: Step) => void,
  send: typeof fetch = fetch,
): Promise<Output> {
  const started = performance.now();
  const answered = (status: number, code?: string) =>
    remember({ kind: "call", name: endpoint.name, status, ms: Math.round(performance.now() - started), code });
  let response: Response;
  try {
    response = await send(fill(endpoint.path, input), {
      method: endpoint.method,
      headers: { accept: "text/event-stream", "content-type": "application/json" },
      body: JSON.stringify(input),
      credentials: "same-origin",
    });
  } catch (cause) {
    answered(0, CALL_REFUSALS.unreachable);
    throw new ApiError(CALL_REFUSALS.unreachable, String(cause), undefined, 0);
  }
  const watched = response.headers.get("content-type")?.startsWith("text/event-stream") ?? false;
  if (!response.ok || !watched || response.body === null) {
    let answer: unknown;
    try {
      answer = await response.json();
    } catch (cause) {
      answered(response.status, CALL_REFUSALS.unreadable);
      throw new ApiError(CALL_REFUSALS.unreadable, String(cause), undefined, response.status);
    }
    if (!response.ok) {
      const refusal = refusalOf(answer as Refusal, response.status, response.statusText);
      answered(response.status, refusal.code);
      throw refusal;
    }
    answered(response.status);
    return answer as Output;
  }
  const reader = response.body.getReader();
  const decoder = new TextDecoder();
  let buffer = "";
  for (;;) {
    const { done, value } = await reader.read();
    if (value) buffer += decoder.decode(value, { stream: true });
    const { complete, rest } = events(buffer);
    buffer = rest;
    for (const event of complete) {
      let data: unknown;
      try {
        data = JSON.parse(event.data);
      } catch (cause) {
        answered(response.status, CALL_REFUSALS.unreadable);
        throw new ApiError(CALL_REFUSALS.unreadable, String(cause), undefined, response.status);
      }
      if (event.name === "step") onstep(data as Step);
      else if (event.name === "done") {
        answered(response.status);
        void reader.cancel();
        return data as Output;
      } else if (event.name === "refused") {
        const refusal = refusalOf(data as Refusal, response.status, "refused");
        answered(refusal.status, refusal.code);
        void reader.cancel();
        throw refusal;
      }
    }
    if (done) break;
  }
  answered(response.status, CALL_REFUSALS.unreadable);
  throw new ApiError(CALL_REFUSALS.unreadable, "the hub stopped before it answered", undefined, response.status);
}
