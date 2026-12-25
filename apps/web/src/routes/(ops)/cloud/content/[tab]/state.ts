// Cloud Admin › Content: its tabs and the kinds each one holds, the page's states (reading, refused,
// shown: the list, or an item open in its form with a change running, done or refused), and the
// small rules the screen applies to what the hub answered (which rows a tab lists, a new item's
// fields, the form's tags as words).

import type { ApiError } from "../../../../../api/call.ts";
import type { ContentAnswer, ContentPreview, ContentRef, ContentRow, ContentType, Item, Kind } from "../../../../../api/generated/content.ts";

/** Each tab of the section, by its folder in meta.ts. */
export type Tab = "posts" | "guides" | "help" | "videos";

/** The kinds each tab lists and makes, its own kind first. */
export const KINDS: Record<Tab, Kind[]> = {
  posts: ["post", "changelog"],
  guides: ["guide", "how_to"],
  help: ["support"],
  videos: ["video"],
};

export const TABS = Object.keys(KINDS) as Tab[];

export function isTab(text: string | undefined): text is Tab {
  return text !== undefined && (TABS as string[]).includes(text);
}

/** Each change the screen sends. */
export type Change = "save" | "publish" | "schedule" | "unpublish" | "delete" | "restore" | "video";

/** An item open in its form: its fields as typed, and the item it changes (none for a new one). */
export interface Draft {
  item: Item;
  was: ContentRef | null;
}

export type ContentState =
  | { kind: "loading" }
  | { kind: "refused"; error: ApiError }
  | {
      kind: "shown";
      answer: ContentAnswer;
      /** The item open in its form, when one is. */
      open?: Draft;
      /** The hub's drawing of the open item and its problems, from the last preview. */
      preview?: ContentPreview;
      /** The preview is being drawn. */
      drawing?: boolean;
      busy?: Change;
      /** The last change the hub took, and what its audit chain recorded. */
      done?: { change: Change; recorded: string };
      error?: { change: Change; error: ApiError };
    };

/** The rows a tab lists: its kinds, newest change first as the hub sent them. */
export const rowsOf = (answer: ContentAnswer, tab: Tab): ContentRow[] => answer.items.filter((row) => KINDS[tab].includes(row.item.kind));

/** The fields of `kind`, as the hub declares them. */
export const typeOf = (answer: ContentAnswer, kind: Kind): ContentType | undefined => answer.types.find((type) => type.kind === kind);

/** Whether `kind` has the field `name`. */
export const hasField = (answer: ContentAnswer, kind: Kind, name: string): boolean => typeOf(answer, kind)?.fields.some((field) => field.name === name) ?? false;

/** An item with every field present: the hub leaves out what is empty, the form fills it in. */
export type Filled = Required<Item>;

export function filled(item: Item): Filled {
  return {
    ...item,
    tags: item.tags ?? [],
    body: item.body ?? "",
    share_image: item.share_image ?? null,
    category: item.category ?? null,
    order: item.order ?? null,
    release: item.release ?? null,
    steps: item.steps ?? [],
    minutes: item.minutes ?? null,
    video: item.video ?? null,
  };
}

/** A new item of `kind`: every field empty, as the hub's Item takes it. */
export function blank(kind: Kind): Filled {
  return {
    kind,
    slug: "",
    title: "",
    description: "",
    author: "",
    tags: [],
    body: "",
    share_image: null,
    category: null,
    order: null,
    release: null,
    steps: kind === "how_to" ? [{ title: "", text: "", image: null, start: null, end: null }] : [],
    minutes: null,
    video: kind === "video" ? { youtube: "", file: null, seconds: null, rendered: false } : null,
  };
}

/** The item as it is sent: the fields its kind does not have emptied, blank optional words as none. */
export function cleaned(answer: ContentAnswer, item: Filled): Filled {
  const has = (name: string) => hasField(answer, item.kind, name);
  const words = (text: string | null | undefined) => (text === null || text === undefined || text.trim() === "" ? null : text.trim());
  const video = has("video") && item.video ? { ...item.video, youtube: words(item.video.youtube), file: words(item.video.file) } : null;
  return {
    ...item,
    slug: item.slug.trim(),
    share_image: words(item.share_image),
    category: has("category") ? words(item.category) : null,
    order: has("order") ? item.order : null,
    release: has("release") ? words(item.release) : null,
    steps: has("steps") ? item.steps.map((step) => ({ ...step, image: words(step.image) })) : [],
    minutes: has("minutes") ? item.minutes : null,
    video: video && (video.youtube || video.file) ? video : has("video") && item.kind === "video" ? video : null,
  };
}

/** Tags as a person types them (`news, launch`) and as the hub keeps them. */
export const tagsFrom = (text: string): string[] =>
  text
    .split(",")
    .map((tag) => tag.trim())
    .filter((tag) => tag !== "");

/** A slug from a title: lowercase words joined by dashes, as the hub takes them. */
export function slugFrom(title: string): string {
  return title
    .normalize("NFKD")
    .replace(/\p{M}/gu, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-+|-+$/g, "")
    .slice(0, 80)
    .replace(/-+$/g, "");
}

/** A datetime-local input's value (`2026-12-24T09:00`, the person's own time) as RFC 3339 UTC. */
export function atFrom(local: string): string | null {
  if (local.trim() === "") return null;
  const at = new Date(local);
  return Number.isNaN(at.getTime()) ? null : `${at.toISOString().slice(0, 19)}Z`;
}

/** The problem the last preview named for `field`, if any. */
export const problemAt = (preview: ContentPreview | undefined, field: string): string | undefined =>
  preview?.problems.find((problem) => problem.field === field)?.message;
