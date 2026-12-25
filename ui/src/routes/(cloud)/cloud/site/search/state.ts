// Site › Search's state: reading, refused, or shown with a save of the codes going on, just done or
// refused; and the small rules the screen applies to what the hub answered: the codes as typed, what
// saving them sends, the changes to review and each page's check in lines. The sitemap, the robots
// rules and the checks are the engine's (`site_search_get`).
import type { ApiError } from "../../../../../api/call.ts";
import type { PageCheck, SitePage, SiteSearchAnswer, SiteVerificationSet } from "../../../../../api/generated/site.ts";
import { content as t } from "./content.ts";

export type SearchState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | {
      kind: "shown";
      answer: SiteSearchAnswer;
      /** A save is going on. */
      saving?: boolean;
      /** What the audit chain recorded of the last save. */
      saved?: string;
      /** Why the last save was refused. */
      error?: ApiError;
    };

/** The codes as typed: empty is none. */
export interface Codes {
  google: string;
  bing: string;
}

/** A page's name in words. */
export const pageName = (page: SitePage) => t.pages[page] ?? page;

/** The codes as kept, for the form. */
export const codesOf = (answer: SiteSearchAnswer): Codes => ({
  google: answer.verification.google ?? "",
  bing: answer.verification.bing ?? "",
});

const kept = (text: string): string | null => (text.trim() === "" ? null : text.trim());

/** What saving `codes` sends: both, empty as none. */
export const sentOf = (codes: Codes): SiteVerificationSet => ({ google: kept(codes.google), bing: kept(codes.bing) });

/** The changes `codes` make to what is kept, each as a line for the review. */
export function changesOf(answer: SiteSearchAnswer, codes: Codes): string[] {
  const was = codesOf(answer);
  const words = (code: string) => kept(code) ?? t.confirm.none;
  const lines: string[] = [];
  if (kept(codes.google) !== kept(was.google)) lines.push(t.confirm.line(t.verification.google.label, words(was.google), words(codes.google)));
  if (kept(codes.bing) !== kept(was.bing)) lines.push(t.confirm.line(t.verification.bing.label, words(was.bing), words(codes.bing)));
  return lines;
}

/** What a page's check found, as lines: what is missing first, then what is unreadable, then what
 * could be richer, then each type that is whole. */
export function checkLines(check: PageCheck): string[] {
  const lines: string[] = [];
  if (check.absent.length > 0) lines.push(t.checks.absent(check.absent.join(", ")));
  for (const data of check.found) if (data.missing.length > 0) lines.push(t.checks.missing(data.kind, data.missing.join(", ")));
  lines.push(...check.unreadable);
  for (const data of check.found) if (data.recommended.length > 0) lines.push(t.checks.richer(data.kind, data.recommended.join(", ")));
  for (const data of check.found) if (data.missing.length === 0 && data.recommended.length === 0) lines.push(t.checks.fine(data.kind));
  return lines;
}
