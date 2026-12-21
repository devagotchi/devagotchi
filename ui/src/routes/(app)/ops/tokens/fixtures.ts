// The answers the /ops/tokens screen's stories and tests show, typed against the generated ops
// types: a change to the Rust shape stops these from compiling. They are shaped as
// `engine/hub/src/ops/service.rs` writes them, with the tool lists' sizes the token-economy plan
// recorded after TOK5 (`.ai/archive/hub-mcp/token-economy.md`) and made-up calls and sessions.

import { ApiError } from "../../../../api/call.ts";
import type { CallDetail, Cost, HopTime, ToolListsAnswer, TokensAnswer } from "../../../../api/generated/ops.ts";

const cost = (text: number, visual = 0, durationMs = 40): Cost => ({
  answer_bytes: text * 4 + (visual > 0 ? 180_000 : 0),
  argument_bytes: 64,
  duration_ms: durationMs,
  text_tokens: text,
  visual_tokens: visual,
});

/** How long each hop of a call routed to a machine took, in microseconds, for `total` ms. */
export const hops = (totalMs: number): HopTime[] => [
  { name: "hub", micros: totalMs * 1000 },
  { name: "link", micros: totalMs * 900 },
  { name: "machine", micros: totalMs * 850 },
  { name: "ipc", micros: totalMs * 600 },
  { name: "broker", micros: totalMs * 550 },
];

/** A day of calls from two sessions of Claude and one call with no session. */
export const tokens: TokensAnswer = {
  hours: 24,
  windows: [1, 24, 168],
  since: "2026-12-01T12:00:00.000Z",
  calls: 6,
  failed: 1,
  total: {
    answer_bytes: 2_200 * 4 + 1_000 * 4 + 40 * 4 + 180_000 + 785 * 4 + 30 * 4,
    argument_bytes: 6 * 64,
    duration_ms: 1_310,
    text_tokens: 2_200 + 1_000 + 40 + 785 + 30,
    visual_tokens: 1_568,
  },
  tools: [
    { tool: "read_file", calls: 2, failed: 0, cost: { ...cost(3_200), answer_bytes: 12_800, argument_bytes: 128, duration_ms: 90 } },
    { tool: "read_image", calls: 1, failed: 0, cost: cost(40, 1_568, 220) },
    { tool: "operation_read", calls: 2, failed: 0, cost: { ...cost(785), argument_bytes: 128, duration_ms: 980 } },
    { tool: "write_file", calls: 1, failed: 1, cost: cost(30, 0, 20) },
  ],
  sessions: [
    {
      session: null,
      client: null,
      calls: 1,
      first_at: "2026-12-02T11:52:10.004Z",
      last_at: "2026-12-02T11:52:10.004Z",
      cost: cost(30, 0, 20),
    },
    {
      session: "4f0c2a9e71b3",
      client: "Claude",
      calls: 3,
      first_at: "2026-12-02T10:15:02.118Z",
      last_at: "2026-12-02T11:40:44.530Z",
      cost: { ...cost(1_785), argument_bytes: 192, duration_ms: 1_070 },
    },
    {
      session: "b81d7e05c6aa",
      client: "Claude",
      calls: 2,
      first_at: "2026-12-02T08:01:30.902Z",
      last_at: "2026-12-02T08:03:12.411Z",
      cost: { ...cost(2_240, 1_568, 220), argument_bytes: 128 },
    },
  ],
  recent: [
    { seq: 412, at: "2026-12-02T11:52:10.004Z", tool: "write_file", session: null, failed: true, cost: cost(30, 0, 20), request_id: "r-000000000000019c", hops: hops(20) },
    { seq: 409, at: "2026-12-02T11:40:44.530Z", tool: "operation_read", session: "4f0c2a9e71b3", failed: false, cost: cost(400, 0, 500), request_id: "r-0000000000000199", hops: hops(500) },
    { seq: 405, at: "2026-12-02T11:02:18.771Z", tool: "operation_read", session: "4f0c2a9e71b3", failed: false, cost: cost(385, 0, 480), request_id: "r-0000000000000195", hops: hops(480) },
    { seq: 401, at: "2026-12-02T10:15:02.118Z", tool: "read_file", session: "4f0c2a9e71b3", failed: false, cost: cost(1_000, 0, 50), request_id: "r-0000000000000191", hops: hops(50) },
    { seq: 388, at: "2026-12-02T08:03:12.411Z", tool: "read_image", session: "b81d7e05c6aa", failed: false, cost: cost(40, 1_568, 220), request_id: "r-0000000000000184", hops: hops(220) },
    { seq: 385, at: "2026-12-02T08:01:30.902Z", tool: "read_file", session: "b81d7e05c6aa", failed: false, cost: cost(2_200, 0, 40), request_id: "r-0000000000000181", hops: hops(40) },
  ],
  kept: 1000,
};

/** The same window with no call in it. */
export const empty: TokensAnswer = {
  ...tokens,
  calls: 0,
  failed: 0,
  total: { answer_bytes: 0, argument_bytes: 0, duration_ms: 0, text_tokens: 0, visual_tokens: 0 },
  tools: [],
  sessions: [],
  recent: [],
};

/** Both surfaces' lists, as the token-economy plan measured them after TOK5. */
export const lists: ToolListsAnswer = {
  surfaces: [
    { surface: "hub", tools: 91, tools_bytes: 122_972, instructions_bytes: 1_958, text_tokens: 31_231 },
    { surface: "local", tools: 41, tools_bytes: 56_703, instructions_bytes: 887, text_tokens: 14_398 },
  ],
};

/** The newest read_file call, opened. */
export const call: CallDetail = {
  seq: 401,
  at: "2026-12-02T10:15:02.118Z",
  tool: "read_file",
  session: "4f0c2a9e71b3",
  client: "Claude",
  failed: false,
  arguments: '{"machine":"office-pc","path":"/home/sam/project/src/main.rs"}',
  output:
    '{"path":"/home/sam/project/src/main.rs","size":3912,"offset":0,"next_offset":3912,"eof":true,"text":"fn main() {\\n    println!(\\"hello\\");\\n}\\n…"}',
  cost: cost(1_000, 0, 50),
  request_id: "r-0000000000000191",
  hops: hops(50),
};

/** The browser is not signed in: `next` is the hub's sign-in page. */
export const signedOut = new ApiError(
  "sign_in_required",
  "Sign in to see what your AI calls cost.",
  "/auth/login?return_to=%2Fops%2Ftokens",
  401,
);

/** The hub could not check the sign-in: `next` is words, not a page. */
export const unavailable = new ApiError(
  "issuer_unavailable",
  "The hub could not check your sign-in just now.",
  "Try again in a moment.",
  503,
);

/** The call is older than the newest the hub keeps. */
export const notKept = new ApiError(
  "call_not_kept",
  "This hub keeps the detail of its newest 1000 calls, in memory: this one is older, was served by another instance, or is not yours.",
  "/ops/tokens",
  404,
);
