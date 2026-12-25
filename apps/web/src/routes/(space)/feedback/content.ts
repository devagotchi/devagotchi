// Every word the feedback page (/feedback) shows (ui.md U8). The address, the title to start
// from and the summary are the engine's (`feedback_get`); these are the words around them.
// `refusals` is checked against the codes the endpoint declares by FeedbackView.test.ts.

import type { FeedbackKind } from "../../../api/generated/feedback.ts";

export const content = {
  title: "Send feedback",
  intro:
    "Tell us what works and what does not. Edit anything below; nothing leaves this hub until you press the button, and then your own browser takes it where it goes.",
  loading: "Getting your summary…",
  fields: {
    title: "Title",
    words: "What happened, or what you would like",
    wordsHint: "In your own words. Leave out passwords, keys and anything private.",
    summary: "What the hub adds",
    summaryHint: "Your hub's build, its machines and your own calls this week, counted. Edit or delete any of it.",
  },
  /** The button, by how the address opens. */
  send: {
    github: "Open a new GitHub issue",
    email: "Write the email",
    web: "Open the feedback form",
  } satisfies Record<FeedbackKind, string>,
  /** What the button does, said before it is pressed. */
  goes: {
    github: (address: string) => `Your browser opens a new issue at ${address} with this filled in. You check it and submit it there.`,
    email: (address: string) => `Your email app opens a message to ${address.replace(/^mailto:/, "")} with this filled in. You send it from there.`,
    web: (address: string) => `Your browser opens ${address}. Copy what you wrote into it there.`,
  } satisfies Record<FeedbackKind, (address: string) => string>,
  copy: "Copy the text",
  copied: "Copied",
  noAddress: {
    title: "This hub has nowhere to send feedback",
    body: "Its owner has not set a feedback address, and its site names no issues page. Copy what you wrote and give it to them.",
  },
  sendsNothing: "The hub sends nothing itself.",
  /** The text an issue or email carries: the person's words, then the hub's summary. */
  body: (words: string, summary: string) => [words.trim(), summary.trim()].filter(Boolean).join("\n\n---\n"),
  refusedTitle: "Your summary could not be read",
  retry: "Try again",
  goNext: "Do that now",
  /** Each refusal the endpoint declares: what happened, and the words of the button that does its `next`. */
  refusals: {
    not_found: { title: "This hub has no feedback page", action: "Try again" },
    not_from_this_hub: { title: "Only this hub's own page gives your summary", action: "Open this page" },
    sign_in_required: { title: "Sign in to send feedback", action: "Sign in" },
    issuer_unavailable: { title: "The hub could not check your sign-in", action: "Try again" },
    unavailable: { title: "The hub could not read what it keeps", action: "Try again" },
  } as Record<string, { title: string; action: string } | undefined>,
  /** The page's own address (the engine's `PAGE_PATH`). */
  paths: {
    here: "/feedback",
  },
} as const;
