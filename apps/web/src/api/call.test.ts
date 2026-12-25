import { describe, expect, it, vi } from "vitest";
import { buffered } from "./buffer.ts";
import { ApiError, CALL_REFUSALS, call, type Endpoint } from "./call.ts";
import { connectorsList } from "./generated/client-catalog.ts";

const json = (status: number, body: unknown) =>
  new Response(JSON.stringify(body), { status, headers: { "content-type": "application/json" } });

const one: Endpoint<{ id: string; note: string }, { ok: boolean }> = {
  name: "things_update",
  method: "PATCH",
  path: "/api/v1/things/{id}",
  refusals: ["thing_missing"],
  ai: { kind: "person_only", why: "a test endpoint" },
  needs: "account",
};

describe("call", () => {
  it("GETs a generated endpoint and returns its typed answer", async () => {
    const send = vi.fn(async () => json(200, { schema: "s", mcp_url: "https://hub.test/mcp", connectors: [] }));
    const answer = await call(connectorsList, undefined, send);
    expect(answer.mcp_url).toBe("https://hub.test/mcp");
    expect(send).toHaveBeenCalledWith("/api/v1/connectors", expect.objectContaining({ method: "GET", body: undefined }));
  });

  it("fills path segments from the input and sends the rest as JSON", async () => {
    const send = vi.fn(async () => json(200, { ok: true }));
    await call(one, { id: "a b", note: "hi" }, send);
    const [path, init] = send.mock.calls[0] as unknown as [string, RequestInit];
    expect(path).toBe("/api/v1/things/a%20b");
    expect(init.body).toBe(JSON.stringify({ id: "a b", note: "hi" }));
  });

  it("sends a GET's input as its query string, leaving out what is absent", async () => {
    const find: Endpoint<{ id: string; q: string; page: number | null }, { ok: boolean }> = {
      name: "things_find",
      method: "GET",
      path: "/api/v1/things/{id}/find",
      refusals: [],
      ai: { kind: "person_only", why: "a test endpoint" },
      needs: "account",
    };
    const send = vi.fn(async () => json(200, { ok: true }));
    await call(find, { id: "a", q: "x y&z", page: null }, send);
    const [path, init] = send.mock.calls[0] as unknown as [string, RequestInit];
    expect(path).toBe("/api/v1/things/a/find?q=x+y%26z");
    expect(init.body).toBeUndefined();
  });

  it("turns a refusal into an ApiError with what to do next", async () => {
    const send = vi.fn(async () =>
      json(404, { error: { code: "thing_missing", message: "There is no such thing.", next: "List the things first." } }),
    );
    const error = await call(one, { id: "x", note: "" }, send).catch((e: unknown) => e);
    expect(error).toBeInstanceOf(ApiError);
    expect(error).toMatchObject({ code: "thing_missing", next: "List the things first.", status: 404 });
  });

  it("says when the hub cannot be reached, never failing silently", async () => {
    const send = vi.fn(async () => {
      throw new TypeError("Failed to fetch");
    });
    const error = await call(connectorsList, undefined, send).catch((e: unknown) => e);
    expect(error).toMatchObject({ code: CALL_REFUSALS.unreachable });
  });
  it("remembers each call's name, status and time in the browser's own buffer", async () => {
    const send = vi.fn(async () => json(404, { error: { code: "thing_missing", message: "gone" } }));
    await expect(call(one, { id: "x", note: "" }, send)).rejects.toBeInstanceOf(ApiError);
    const last = JSON.parse(buffered().at(-1) ?? "{}") as Record<string, unknown>;
    expect(last).toMatchObject({ kind: "call", name: "things_update", status: 404, code: "thing_missing" });
    expect(typeof last.ms).toBe("number");
  });
});
