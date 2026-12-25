// Every word the asks show (ui.md U8), on their page and on Home. The asks themselves are the
// engine's (`asks_list`); these are the words around them.
import type { AskKind } from "../../../api/generated/input.ts";

const when = new Intl.DateTimeFormat("en", { timeStyle: "short" });

export const content = {
  title: "Waiting for you",
  intro: "Everything your AI and your machines asked you, from every place. Answer each one once: it leaves every list, here, on your phone and in your chat.",
  loading: "Reading what waits for you…",
  refusedTitle: "What waits for you could not be read",
  empty: { title: "Nothing waits for you", body: "When your AI asks for something only you can give, it shows here, on your phone and in your email." },
  unread: "Some of what waits for you could not be read just now; this list may be missing it.",
  /** Shown while the hub tells none of the person's devices. */
  untold: {
    title: "You are not told when something waits",
    body: "Turn on notifications and these reach your phone, so your AI keeps working while you are away.",
    action: "Turn on notifications",
    path: "/notify",
  },
  kinds: {
    join: "A machine joining",
    access: "Machine access",
    root_step: "Run as root",
    approval: "Approval",
    input: "Something only you can give",
  } satisfies Record<AskKind, string>,
  askedBy: (who: string) => `Asked by ${who}`,
  ends: (at: number) => `Waits until ${when.format(new Date(at * 1000))}`,
  code: "Code it shows",
  approve: "Approve",
  open: "Open to answer",
  count: (n: number) => (n === 1 ? "1 thing waits for you" : `${n} things wait for you`),
  refusals: {
    not_from_this_hub: "Only from this hub's own pages",
    sign_in_required: "Sign in first",
    issuer_unavailable: "The hub could not reach its store",
  } as Record<string, string>,
};
