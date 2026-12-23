// Every word of the reset page (ui.md U8), in plain words. The refusals are the engine's
// (`identity_password_reset_ask`, `identity_password_reset`). No product name.

export const content = {
  title: "Reset your password",
  summary: "We email you a link; on it you choose a new password.",
  loading: "Reading this hub…",
  refusedTitle: "This page could not be read",
  retry: "Try again",
  ask: {
    card: "Where should the link go?",
    login: "Email or username",
    loginHint: "The address or username you sign in with.",
    submit: "Email me a link",
    noMail: "This hub cannot send email yet, so it cannot mail you a link. Ask whoever runs it to set up email, or to set a new password for you.",
  },
  asked: {
    title: "Check your email",
    body: (minutes: number) =>
      `If that address or username has an account here, a link is on its way. It works once, for ${minutes} minutes. Nothing arrived? Look in your spam folder, then ask again.`,
  },
  set: {
    card: "Choose a new password",
    password: "New password",
    hint: "At least {n} characters. A short sentence you will remember works well.",
    submit: "Save my new password",
    ends: "Saving it signs you out everywhere you are signed in.",
  },
  done: { title: "Your password is changed", body: "Sign in with it now.", signIn: "Sign in" },
  password: { show: "Show", hide: "Hide", strength: "Strength", levels: ["Too weak", "Weak", "Fair", "Good", "Strong"] as const },
  refusals: {
    not_found: "This hub has no accounts of its own",
    not_from_this_hub: "Only from this hub's own page",
    invalid_request: "That was not understood",
    no_mail: "This hub cannot send email",
    issuer_unavailable: "The hub could not reach its store",
    invalid_link: "This link no longer works",
    builtin_reset: "Not for the built-in account",
    password_short: "That password is too short",
    password_weak: "Choose a harder password",
  } as Record<string, string>,
  paths: { again: "/reset", signIn: "/auth/login" },
};

/** `text` with `{n}` as `n`. */
export const withMin = (text: string, n: number) => text.replace("{n}", String(n));
