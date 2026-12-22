// The setup guide's steps, from the claim to customers starting for free, read from the engine
// (tenancy_service_get, and dns_get for the domain): shared by Overview's Setup page, which lists
// them, and its Summary, which says how many are left.

import type { DnsAnswer } from "../../../api/generated/dns.ts";
import type { ServiceAnswer } from "../../../api/generated/tenancy.ts";
import { content } from "./content.ts";

/** A guide the Setup page opens in a dialog: the exact steps, and the address or command to copy. */
export type SetupGuide = "domain" | "mail" | "google" | "github" | "search";

export interface SetupStep {
  id: keyof typeof content.setup.items;
  /** Ready, to do, or not something the hub can check (`null`). */
  ready: boolean | null;
  optional?: boolean;
  /** Where its button goes: a page, or a guide. */
  go: { page: string } | { guide: SetupGuide };
}

/** Every one of the service's hosts right at its DNS provider, as the DNS screen reads them. */
const dnsRight = (dns?: DnsAnswer) => dns?.reading === "read" && dns.hosts.length > 0 && dns.hosts.every((host) => host.state === "right");

/** The steps in order; payments only where the edition has Billing. */
export function setupSteps(service: ServiceAnswer, dns: DnsAnswer | undefined, billing: boolean): SetupStep[] {
  const offered = (name: string) => service.sign_in.some((provider) => provider.name === name);
  return [
    { id: "ownership", ready: true, go: { page: content.paths.staff } },
    // Its own hosts come from the installer (the guide); once it has them, the DNS screen keeps their records.
    { id: "domain", ready: service.hosts && dnsRight(dns), go: service.hosts ? { page: content.paths.dns } : { guide: "domain" } },
    { id: "mail", ready: service.mail, go: { guide: "mail" } },
    { id: "google", ready: offered("google"), go: { guide: "google" } },
    { id: "github", ready: offered("github"), go: { guide: "github" } },
    { id: "search", ready: null, go: { guide: "search" } },
    { id: "signUp", ready: service.sign_up_chosen, go: { page: content.paths.signups } },
    { id: "plans", ready: service.plans_saved, go: { page: content.paths.plans } },
    ...(billing ? [{ id: "payments" as const, ready: null, go: { page: content.paths.payments } }] : []),
    { id: "staff", ready: service.staff > 0, optional: true, go: { page: content.paths.staff } },
  ];
}

/** How many of the steps that count are ready: not the optional ones, nor those the hub cannot check. */
export function setupProgress(steps: SetupStep[]): { done: number; of: number } {
  const counted = steps.filter((step) => step.ready !== null && !step.optional);
  return { done: counted.filter((step) => step.ready).length, of: counted.length };
}
