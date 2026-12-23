import { describe, expect, it, vi } from "vitest";
import { buffered } from "./buffer.ts";
import { ApiError, CALL_REFUSALS, type Endpoint } from "./call.ts";
import { events, stream } from "./stream.ts";

interface Step {
  kind: string;
  words: string;
}

const fixing: Endpoint<{ hosts: string[] }, { changed: number }> = {
  name: "things_fix",
  method: "POST",
  path: "/api/v1/things/fix",
  refusals: ["thing_failed"],
  ai: { kind: "person_only", why: "a test endpoint" },
  needs: "account",
};

/** An event stream that arrives in `pieces`, each read on its own, as a slow network gives it. */
function watched(pieces: string[]): Response {
  const encoder = new TextEncoder();
  const body = new ReadableStream<Uint8Array>({
    start(controller) {
      for (const piece of pieces) controller.enqueue(encoder.encode(piece));
      controller.close();
    },
  });
  return new Response(body, { status: 200, headers: { "content-type": "text/event-stream" } });
}

const step = (kind: string, words: string) => `event: step\ndata: ${JSON.stringify({ kind, words })}\n\n`;

describe("stream", () => {
  it("asks to watch the call, hands each step on as it arrives, then returns the answer", async () => {
    const seen: Step[] = [];
    const send = vi.fn(async () =>
      watched([
        step("zone", "Found the zone example.com at Cloudflare."),
        // One event split across two reads, as the network may split it.
        "event: step\ndata: {\"kind\":\"read\",",
        "\"words\":\"Read app.example.com: no address records; it needs a change.\"}\n\n",
        `: keep-alive\n\nevent: done\ndata: ${JSON.stringify({ changed: 1 })}\n\n`,
      ]),
    );
    const answer = await stream<{ hosts: string[] }, { changed: number }, Step>(fixing, { hosts: [] }, (each) => seen.push(each), send);
    expect(answer).toEqual({ changed: 1 });
    expect(seen.map((each) => each.kind)).toEqual(["zone", "read"]);
    expect(seen[1]!.words).toBe("Read app.example.com: no address records; it needs a change.");
    const [path, init] = send.mock.calls[0] as unknown as [string, RequestInit];
    expect(path).toBe("/api/v1/things/fix");
    expect(init.method).toBe("POST");
    expect((init.headers as Record<string, string>).accept).toBe("text/event-stream");
    expect(init.body).toBe(JSON.stringify({ hosts: [] }));
    const last = JSON.parse(buffered().at(-1) ?? "{}") as Record<string, unknown>;
    expect(last).toMatchObject({ kind: "call", name: "things_fix", status: 200 });
  });

  it("throws a refusal that ends the stream as the ApiError call would have thrown, after its steps", async () => {
    const seen: Step[] = [];
    const refusal = { error: { code: "thing_failed", message: "Made 1 change. Nothing after it was changed.", next: "/things" }, status: 502 };
    const send = vi.fn(async () => watched([step("change", "Added A 203.0.113.7."), `event: refused\ndata: ${JSON.stringify(refusal)}\n\n`]));
    const error = await stream(fixing, { hosts: [] }, (each: Step) => seen.push(each), send).catch((caught: unknown) => caught);
    expect(error).toBeInstanceOf(ApiError);
    expect(error).toMatchObject({ code: "thing_failed", message: refusal.error.message, next: "/things", status: 502 });
    expect(seen).toHaveLength(1);
  });

  it("throws a refusal made before the act began, sent as plain JSON with its status", async () => {
    const send = vi.fn(
      async () =>
        new Response(JSON.stringify({ error: { code: "not_permitted", message: "Your role does not include service:manage.", next: "/x" } }), {
          status: 403,
          headers: { "content-type": "application/json" },
        }),
    );
    const onstep = vi.fn();
    await expect(stream(fixing, { hosts: [] }, onstep, send)).rejects.toMatchObject({ code: "not_permitted", status: 403 });
    expect(onstep).not.toHaveBeenCalled();
  });

  it("returns a hub's plain answer when it did not stream", async () => {
    const send = vi.fn(async () => new Response(JSON.stringify({ changed: 0 }), { status: 200, headers: { "content-type": "application/json" } }));
    expect(await stream(fixing, { hosts: [] }, vi.fn(), send)).toEqual({ changed: 0 });
  });

  it("says the hub was unreachable, or stopped before it answered", async () => {
    const down = vi.fn(async () => {
      throw new TypeError("Failed to fetch");
    });
    await expect(stream(fixing, { hosts: [] }, vi.fn(), down)).rejects.toMatchObject({ code: CALL_REFUSALS.unreachable });
    const cut = vi.fn(async () => watched([step("zone", "Found the zone.")]));
    await expect(stream(fixing, { hosts: [] }, vi.fn(), cut)).rejects.toMatchObject({ code: CALL_REFUSALS.unreadable });
  });
});

describe("events", () => {
  it("reads complete events and keeps the one not yet finished", () => {
    const { complete, rest } = events("event: step\r\ndata: 1\r\n\r\n: comment\n\nevent: done\ndata: {");
    expect(complete).toEqual([{ name: "step", data: "1" }]);
    expect(rest).toBe("event: done\ndata: {");
  });
});
