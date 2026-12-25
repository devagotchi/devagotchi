// The states of Cloud Admin's console pages: reading, refused, or shown with what a change is doing,
// what it recorded, or why it was refused.

import { ApiError } from "../../../api/call.ts";
import type { ConsoleAnswer, PlansAnswer, RoleLinkMade, ServiceAnswer, UsageAnswer } from "../../../api/generated/tenancy.ts";
import type { CheckResult, ProvidersAnswer } from "../../../api/generated/providers.ts";
import type { SettingsAnswer } from "../../../api/generated/settings.ts";

export type ConsoleState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | {
      kind: "shown";
      console: ConsoleAnswer;
      /** What a change is doing now: the customer or staff row it is about, or `invite`. */
      busy?: string;
      /** A role link just made, shown once. */
      made?: RoleLinkMade;
      /** Why the last change was not made. */
      error?: ApiError;
    };

/** Where Cloud Admin shows one customer: Customers › A customer, their space named in the address.
 * Every list of customers links a row here through this, core's and an edition's alike. */
export const customerHref = (tenant: string) => `/cloud/customers/customer?tenant=${encodeURIComponent(tenant)}`;

/** A `next` that is one of the hub's pages, rather than words to read. */
export const isPage = (next: string | undefined): next is string => next !== undefined && next.startsWith("/");

/** What the engine answered, or nothing when it refused this viewer's role (`not_permitted`): a
 * tile of a page that reads several answers is shown by its own answer, so a role without one of
 * them still opens the page. Any other refusal is the page's. */
export async function permitted<T>(answer: Promise<T>): Promise<T | undefined> {
  try {
    return await answer;
  } catch (error) {
    if (error instanceof ApiError && error.code === "not_permitted") return undefined;
    throw error;
  }
}

/** The overview: the console and what everyone used over a range of days, read together with the
 * service (its setup counted by the engine). The customers
 * and the usage are each shown only when the viewer's role holds them (`customers:read`,
 * `insights:read`): the engine's answer, not the page's own rule. */
export type OverviewState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | {
      kind: "shown";
      /** The customers, when the viewer may read them. */
      console?: ConsoleAnswer;
      /** What everyone used, when the viewer may read the service's measurements. */
      usage?: UsageAnswer;
      /** What is set up and how it runs. */
      service?: ServiceAnswer;
    };

/** Overview's Setup page: the service, with its setup's steps as the engine reads them. */
export type SetupState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; service: ServiceAnswer };

/** The Plans tab: reading the plans, refused, or shown with a save running, done or refused. */
export type PlansState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; plans: PlansAnswer; busy?: boolean; done?: boolean; error?: ApiError };

/** Settings → Providers: reading them, refused, or shown with a change running, what it recorded
 * and the provider's check, or why it was refused. */
export type ProvidersState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | { kind: "shown"; answer: ProvidersAnswer; busy?: boolean; recorded?: string; check?: CheckResult | null; error?: ApiError };

/** Settings → Service: reading the hub's settings, refused, or shown with a group saving, the
 * last save (its group and the keys it changed), or why a group's save was refused. */
export type ServiceSettingsState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | {
      kind: "shown";
      answer: SettingsAnswer;
      saving?: string;
      saved?: { group: string; changed: string[] };
      error?: { group: string; error: ApiError };
    };
