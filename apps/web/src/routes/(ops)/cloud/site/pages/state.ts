// Site › Pages' state: reading, refused, or the list shown with a page open in its editor and a
// change going on, done or refused; and the small rules the screen applies to what the hub answered:
// a page's draft from its row, what saving it sends, the words its previews show while it is typed,
// the changes to review and whether a field is over its limit. The words and the limits are the
// engine's (`site_pages_list`).
import type { ApiError } from "../../../../../api/call.ts";
import type { PageWords, SitePage, SitePageRow, SitePageSave, SitePagesAnswer } from "../../../../../api/generated/site.ts";
import { charactersIn } from "#coldlight/primitives/Field/Field.variants.ts";
import { content as t } from "./content.ts";

/** Each change the screen sends. */
export type Change = "save" | "restore";

export type PagesState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | {
      kind: "shown";
      answer: SitePagesAnswer;
      /** The page open in its editor, when one is. */
      open?: SitePage;
      busy?: Change;
      /** The last change the hub took, and what its audit chain recorded. */
      done?: { change: Change; recorded: string };
      error?: { change: Change; error: ApiError };
    };

/** A page's words as its editor holds them: empty is the site's own. */
export interface Draft {
  title: string;
  description: string;
  image: string;
  indexed: boolean;
}

/** A page's name in words. */
export const pageName = (page: SitePage) => t.pages[page] ?? page;

/** The row of `page`. */
export const rowOf = (answer: SitePagesAnswer, page: SitePage | undefined): SitePageRow | undefined =>
  answer.pages.find((row) => row.page === page);

/** The editor's words for `row`: what staff set, else empty (the site's own). */
export function draftOf(row: SitePageRow): Draft {
  return {
    title: row.edit?.title ?? "",
    description: row.edit?.description ?? "",
    image: row.edit?.image ?? "",
    indexed: row.indexed,
  };
}

/** Words as the hub keeps them: one line, none when empty. */
const kept = (text: string): string | null => {
  const line = text.split(/\s+/u).filter((word) => word !== "").join(" ");
  return line === "" ? null : line;
};

/** What saving `draft` sends for `page`. */
export const sentOf = (page: SitePage, draft: Draft): SitePageSave => ({
  page,
  title: kept(draft.title),
  description: kept(draft.description),
  image: draft.image === "" ? null : draft.image,
  indexed: draft.indexed,
});

/** What the page will show with `draft`: its words over the site's own. */
export function shownWith(row: SitePageRow, draft: Draft): PageWords {
  return {
    title: kept(draft.title) ?? row.own.title,
    description: kept(draft.description) ?? row.own.description,
    image: draft.image === "" ? row.own.image : draft.image,
  };
}

/** Where this hub serves the picture `name`, if it is one of the site's. */
export const pictureUrl = (answer: SitePagesAnswer, name: string | null | undefined): string | undefined =>
  answer.pictures.find((picture) => picture.name === name)?.url;

/** Whether a field of the draft holds more than its limit. */
export const over = (answer: SitePagesAnswer, draft: Draft) =>
  charactersIn(kept(draft.title)) > answer.title_max || charactersIn(kept(draft.description)) > answer.description_max;

/** The draft's changes from what is kept, each as a line for the review. */
export function changesOf(row: SitePageRow, draft: Draft): string[] {
  const was = draftOf(row);
  const words = (text: string) => kept(text) ?? t.confirm.empty;
  const fields = t.editor.fields;
  const lines: string[] = [];
  if (kept(draft.title) !== kept(was.title)) lines.push(t.confirm.line(fields.title.label, words(was.title), words(draft.title)));
  if (kept(draft.description) !== kept(was.description)) lines.push(t.confirm.line(fields.description.label, words(was.description), words(draft.description)));
  if (draft.image !== was.image) lines.push(t.confirm.line(fields.image.label, words(was.image), words(draft.image)));
  if (draft.indexed !== was.indexed) lines.push(t.confirm.line(fields.indexed.label, was.indexed ? t.confirm.yes : t.confirm.no, draft.indexed ? t.confirm.yes : t.confirm.no));
  return lines;
}
