// Where the feedback button takes the person: the owner's address with their title and text
// filled in, so their own browser or email app does the sending. Nothing here talks to the hub.

import type { FeedbackDraft } from "../../../api/generated/feedback.ts";

/** A GitHub address carries at most this much text; the rest is left for the person to paste. */
export const MOST_CHARS = 6000;

/** The address the button opens for `draft`, with `title` and `body`; `null` when there is none. */
export function sendTo(draft: FeedbackDraft, title: string, body: string): string | null {
  if (draft.address === null) return null;
  const text = body.length > MOST_CHARS ? body.slice(0, MOST_CHARS) : body;
  const query = (titleKey: string) =>
    `${titleKey}=${encodeURIComponent(title.trim())}&body=${encodeURIComponent(text)}`;
  switch (draft.kind) {
    case "github":
      return `${draft.address}?${query("title")}`;
    case "email":
      return `${draft.address}?${query("subject")}`;
    case "web":
      return draft.address;
  }
}
