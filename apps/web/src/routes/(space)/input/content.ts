// Every word the page where a person answers an AI's request (/input) shows (ui.md U8). What the
// request does, who asked and each question are the engine's (`input_get`); what answering
// recorded is too (`input_submit`). These are the words around them. `refusals` is checked
// against the codes the two endpoints declare by InputView.test.ts.

const when = new Intl.DateTimeFormat("en", { dateStyle: "medium", timeStyle: "short", timeZone: "UTC" });

export const content = {
  title: "Your AI asks",
  intro:
    "An AI app connected to your account needs something only you can give. What you type here goes straight to this hub: a key is kept encrypted, and your AI never sees it.",
  loading: "Reading the request…",
  time: (rfc3339: string) => `${when.format(new Date(rfc3339))} UTC`,
  asked: {
    by: (app: string) => `${app} asks for this`,
    byUnknown: "An AI app connected to your account asks for this",
    until: (at: string) => `Answer by ${at}.`,
    secretHint: "Typed here only, then kept encrypted. Your AI never sees it, and it is not shown again.",
    keptHint: "One is kept already: leave it empty to keep it.",
    looks: (hint: string) => `It looks like ${hint}.`,
    makeOne: "Make one",
    choose: "Choose one",
    submit: "Send to this hub",
    sending: "Checking it…",
  },
  answered: {
    title: "Done",
    secret: (label: string) => `${label}: set`,
    body: "Your AI sees that it is set, never what you typed. You can close this page.",
  },
  recorded: "Recorded on your account",
  refusedTitle: "This request could not be read",
  answerRefused: "That answer was not kept",
  noRequest: {
    code: "no_request",
    message: "This page needs the link your AI gave you.",
    next: "Open the link your AI gave you, as it is.",
  },
  retry: "Try again",
  goNext: "Do that now",
  /** Each refusal the two endpoints declare: what happened, and the words of the button that does its `next`. */
  refusals: {
    no_request: { title: "This link is not whole", action: "Try again" },
    not_found: { title: "This hub keeps no accounts", action: "Try again" },
    not_from_this_hub: { title: "Only this hub's own page answers a request", action: "Open this page" },
    sign_in_required: { title: "Sign in to answer your AI", action: "Sign in" },
    invalid_request: { title: "The hub did not understand that answer", action: "Try again" },
    input_not_yours: { title: "This request is not for your account", action: "Read it again" },
    input_expired: { title: "This request has ended", action: "Read it again" },
    input_answered: { title: "This request is answered already", action: "Read it again" },
    input_missing: { title: "A question has no answer yet", action: "Try again" },
    unknown_service: { title: "That service is not offered any more", action: "Try again" },
    invalid_name: { title: "That name will not do", action: "Try again" },
    invalid_key: { title: "That is not a whole key", action: "Try again" },
    key_refused: { title: "The service refused that key", action: "Try again" },
    check_failed: { title: "The service could not check the key", action: "Try again" },
    service_unreachable: { title: "The service did not answer", action: "Try again" },
    turned_off: { title: "This is turned off on this hub for now", action: "Try again" },
    issuer_unavailable: { title: "The hub could not reach its store", action: "Try again" },
  } as Record<string, { title: string; action: string } | undefined>,
  /** The page's own address (the engine's `PAGE_PATH`), and the query field its link carries. */
  paths: {
    here: "/input",
    request: "request",
  },
} as const;
