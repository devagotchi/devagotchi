// Cloud Admin › Settings › DNS: its states (reading, refused, or shown with a fix or a check
// running, the fix's steps as they come, a fix's result, a fix refused, and a re-read that
// failed), what the answer says in one
// line, which hosts a fix touches and what a confirmation sends, and reading again whenever the
// page is seen again (the person may have changed a record at the provider meanwhile).

import type { ApiError } from "../../../../../api/call.ts";
import type { DnsAnswer, DnsFix, DnsFixed, DnsHost, DnsReading, DnsStep, DomainAnswer } from "../../../../../api/generated/dns.ts";

/** The "Your domain" card: read beside the records, on its own, so one failing leaves the other. */
export type DomainState = { kind: "loading" } | { kind: "shown"; answer: DomainAnswer } | { kind: "refused"; error: ApiError };

export type DnsScreenState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | {
      kind: "shown";
      answer: DnsAnswer;
      /** When this answer was read, in Unix seconds by the browser's clock. */
      at: number;
      /** A fix being sent, or a read again the person asked for; every control waits until it is answered. */
      busy?: "fix" | "check";
      /** The last fix the hub made: each change, and each host it left with why. */
      fixed?: DnsFixed;
      /** Why the last fix was refused. */
      error?: ApiError;
      /** Reading again failed: what is shown is the last answer, as of `at`. */
      stale?: ApiError;
      /** Each step of the fix running, as the hub takes it, or of the last fix. */
      steps?: DnsStep[];
    };

/** What the answer says, in the one line at the top. */
export type DnsStatus =
  | { kind: "right"; of: number }
  | { kind: "change"; wrong: number; of: number }
  | { kind: Exclude<DnsReading, "read"> };

export function statusOf(answer: DnsAnswer): DnsStatus {
  if (answer.reading !== "read") return { kind: answer.reading };
  const wrong = answer.hosts.filter((host) => host.state !== "right").length;
  return wrong === 0 ? { kind: "right", of: answer.hosts.length } : { kind: "change", wrong, of: answer.hosts.length };
}

/** Whether this person can have the hub set the records here: the provider read, one the hub
 * sets records at, and a role with `service:manage`. */
export const canFix = (answer: DnsAnswer) => answer.can_change && answer.reading === "read" && answer.provider?.sets_records === true;

/** The hosts a fix would change, in the hub's order. */
export const needingFix = (answer: DnsAnswer) => answer.hosts.filter((host) => host.plan.length > 0);

/** Whether a host's changes are made: a replacement only when the person chose it. */
export const takes = (host: DnsHost, replacing: Record<string, boolean>) => !host.needs_replace || replacing[host.host] === true;

/** How many changes a confirmation of `hosts` makes, with the replacements chosen. */
export const changesMade = (hosts: DnsHost[], replacing: Record<string, boolean>) =>
  hosts.filter((host) => takes(host, replacing)).reduce((count, host) => count + host.plan.length, 0);

/** What a confirmation sends: exactly the hosts it listed, and the replacements ticked among them. A
 * host listed but not chosen for replacing is left by the hub, which says why. */
export function fixOf(hosts: DnsHost[], replacing: Record<string, boolean>): DnsFix {
  return {
    hosts: hosts.map((host) => host.host),
    replace: hosts.filter((host) => host.needs_replace && replacing[host.host] === true).map((host) => host.host),
  };
}

/** Where each reading's next step is, when it is on this hub: the Providers screen, or reading again. */
export const READING_NEXT: Record<Exclude<DnsReading, "read">, "providers" | "check" | null> = {
  no_names: null,
  no_address: null,
  no_provider: "providers",
  not_supported: "providers",
  no_zone: "providers",
  refused: "providers",
  failed: "check",
};

/** The refusals of a fix after which something may have changed at the provider: those before the
 * failed step were made (`dns::service::fix`), so the page reads the records again. */
export const MAY_HAVE_CHANGED: readonly string[] = ["dns_refused", "dns_failed", "issuer_unavailable"];

/** Runs `read` each time the page becomes visible again; the function it returns stops it. */
export function whenSeenAgain(read: () => void, doc: Document = document): () => void {
  const seen = () => {
    if (doc.visibilityState === "visible") read();
  };
  doc.addEventListener("visibilitychange", seen);
  return () => doc.removeEventListener("visibilitychange", seen);
}
