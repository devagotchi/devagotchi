// Cloud Admin › Settings › Email: its states (reading, refused, shown with a save or a test running,
// the last save's or test's outcome), the records' own (read beside the rest, set on the person's
// say), and the few rules the page draws by: how the providers are grouped, which fields a provider
// asks for and their defaults, what a save sends (a secret left empty keeps the one in use, for the
// same provider), and which records the hub can set.

import type { ApiError } from "../../../../../api/call.ts";
import type {
  MailAnswer,
  MailRecord,
  MailRecordsAnswer,
  MailSave,
  MailTested,
  ProviderEntry,
} from "../../../../../api/generated/notify.ts";

export type EmailState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | {
      kind: "shown";
      answer: MailAnswer;
      /** A save or a test being sent; every control waits until it is answered. */
      busy?: "save" | "test";
      /** What the provider said when the last save was proven. */
      saved?: string;
      /** Why the last save, or test, was refused. */
      error?: ApiError;
      /** The last test's outcome. */
      tested?: MailTested;
    };

export type RecordsState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | {
      kind: "shown";
      answer: MailRecordsAnswer;
      busy?: boolean;
      /** Each change the last set made, in words. */
      changed?: string[];
      error?: ApiError;
    };

/** How the providers are offered: mailbox presets, the sending services' APIs, then any server. */
export type Group = "mailbox" | "api" | "custom";

export const groupOf = (provider: ProviderEntry): Group =>
  provider.via === "api" ? "api" : provider.preset ? "mailbox" : "custom";

export function groupsOf(providers: ProviderEntry[]): { group: Group; providers: ProviderEntry[] }[] {
  const order: Group[] = ["mailbox", "api", "custom"];
  return order
    .map((group) => ({ group, providers: providers.filter((provider) => groupOf(provider) === group) }))
    .filter((each) => each.providers.length > 0);
}

/** What the form starts with: each field empty, or its default. */
export const startOf = (provider: ProviderEntry): Record<string, string> =>
  Object.fromEntries(provider.credentials.map((credential) => [credential.id, credential.default ?? ""]));

/** Whether a secret left empty keeps the one the provider in use holds. */
export const keepsSecrets = (answer: MailAnswer, provider: ProviderEntry) =>
  answer.in_use?.source === "provider" && answer.in_use.provider === provider.id;

/** What a save sends: the fields typed (empty ones left out), and the address mail is sent as. */
export function saveOf(provider: ProviderEntry, typed: Record<string, string>, from: string): MailSave {
  const credentials = Object.fromEntries(
    Object.entries(typed)
      .map(([id, value]) => [id, value.trim()] as const)
      .filter(([, value]) => value !== ""),
  );
  return { provider: provider.id, credentials, from: from.trim() };
}

/** Whether a field must be given: not optional, and not a secret the provider in use keeps. */
export const required = (answer: MailAnswer, provider: ProviderEntry, id: string) => {
  const credential = provider.credentials.find((each) => each.id === id);
  if (!credential || credential.optional) return false;
  return !(credential.secret && keepsSecrets(answer, provider));
};

/** The records the hub can set now. */
export const settable = (answer: MailRecordsAnswer): MailRecord[] => (answer.can_set ? answer.records.filter((record) => record.settable) : []);

/** The provider's links the operator opens, in the order they are needed. */
export const LINKS = ["sign-up", "create", "docs"] as const;

/** A setting or secret of the provider in use, by the label its catalog entry gives it. */
export const labelOf = (answer: MailAnswer, id: string) =>
  answer.providers.find((each) => each.id === answer.in_use?.provider)?.credentials.find((each) => each.id === id)?.label ?? id;
