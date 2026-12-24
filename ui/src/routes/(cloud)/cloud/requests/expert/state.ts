// Cloud Admin › Requests › Talk to an expert: reading the requests, refused, or shown with what was
// read; a change busy (the request's id), refused, or just made (the words the audit chain has).
// The requests, their kinds and states, and whether the hub sends mail are the engine's
// (`feedback_requests_list`, `feedback_request_answer`, `feedback_request_close`).

import type { ApiError } from "../../../../../api/call.ts";
import type { ExpertRequest, RequestsAnswer } from "../../../../../api/generated/feedback.ts";

export type RequestsState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; requests: RequestsAnswer; busy?: string; error?: ApiError; recorded?: string };

/** An answer as its form holds it. */
export interface Draft {
  reply: string;
  /** Send it to the visitor by email (the hub must send mail). */
  mail: boolean;
}

/** The requests waiting for an answer, the oldest first, so the longest waiting is on top. */
export const waiting = (requests: ExpertRequest[]) => [...requests.filter((request) => request.status === "new")].reverse();

/** The requests answered or closed, newest first, as the engine lists them. */
export const settled = (requests: ExpertRequest[]) => requests.filter((request) => request.status !== "new");

/** A time in seconds as a day and an hour, in UTC. */
export const when = (seconds: number) => new Date(seconds * 1000).toISOString().slice(0, 16).replace("T", " ");

/** Where "Write to them" goes: a new email to the visitor, about their request. */
export const writeTo = (request: ExpertRequest, subject: string) => `mailto:${request.email}?subject=${encodeURIComponent(subject)}`;
