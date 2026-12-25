// What the requests' endpoints answer, as recorded, typed against the generated client: for the
// stories and the tests.

import { ApiError } from "../../../../../api/call.ts";
import type { ExpertRequest, RequestsAnswer } from "../../../../../api/generated/feedback.ts";

const NOW = 1_800_000_000;
const request = (extra: Partial<ExpertRequest>): ExpertRequest => ({
  id: "req_0123456789abcdef",
  kind: "setup",
  name: "Ada Lovelace",
  email: "ada@example.org",
  company: "Analytical Engines",
  builds: "With Claude",
  message: "I build with Claude and want my own server.\nWhere do I start?",
  status: "new",
  asked_at: NOW,
  answered_by: null,
  answered_at: null,
  reply: null,
  mailed: false,
  ...extra,
});

const requests: ExpertRequest[] = [
  request({ id: "req_00000000000000a3", name: "Grace Hopper", email: "grace@example.org", kind: "managed", company: null, builds: null, message: "Can you run a hub for me?", asked_at: NOW - 600 }),
  request({ asked_at: NOW - 7_200 }),
  request({
    id: "req_00000000000000a1",
    name: "Alan Turing",
    email: "alan@example.org",
    kind: "question",
    message: "Does it work with Cursor?",
    status: "answered",
    asked_at: NOW - 90_000,
    answered_by: "Katherine",
    answered_at: NOW - 86_000,
    reply: "Yes: add the address in Cursor's MCP settings and approve it once.",
    mailed: true,
  }),
  request({
    id: "req_00000000000000a0",
    name: "Spam Bot",
    kind: "question",
    email: "bot@spam.example",
    company: null,
    builds: null,
    message: "Buy now",
    status: "closed",
    asked_at: NOW - 200_000,
    answered_by: "Katherine",
    answered_at: NOW - 190_000,
  }),
];

const some: RequestsAnswer = { requests, can_answer: true, mail: true, notifies: true };

export const fixtures = {
  some,
  empty: { requests: [], can_answer: true, mail: true, notifies: true } satisfies RequestsAnswer,
  noMail: { ...some, mail: false, notifies: false } satisfies RequestsAnswer,
  unheard: { ...some, notifies: false } satisfies RequestsAnswer,
  readOnly: { ...some, can_answer: false } satisfies RequestsAnswer,
  waitingId: "req_0123456789abcdef",
  store: new ApiError("issuer_unavailable", "The hub could not reach its store just now. Nothing was changed; try again in a minute.", "/cloud/requests/expert", 503),
  settledAlready: new ApiError("already_settled", "Someone answered or closed this request already; read the list again.", "/cloud/requests/expert", 409),
};
