// Every word of the welcome page (ui.md U8), in plain words, for someone the team added who does
// not code. What they receive, the team's note, their offers and every refusal are the engine's
// (`identity_welcome_check`, `identity_welcome_set`); these are the words around them. No product
// name: the hub's site names it.

export const content = {
  title: "Your account is ready",
  summary: "The team made your account for you. Choose your password, and you are in.",
  loading: "Opening your welcome…",
  refusedTitle: "This page could not be read",
  retry: "Try again",
  ready: {
    /** Their first name when staff gave one: their plan may ask none (Settings › Sign-up fields). */
    hello: (name: string) => (name.trim() ? `Welcome, ${name}.` : "Welcome."),
    receives: "What you receive",
    note: "A note from the team",
    offers: "Your offers",
  },
  set: {
    card: "Choose your password",
    email: "You sign in with",
    emailHint: "Your email, as the team gave it. Your password goes with it.",
    password: "Password",
    hint: "At least {n} characters. A short sentence you will remember works well.",
    submit: "Save my password",
    next: "Next you choose your username and confirm your age. It takes a minute.",
  },
  spent: {
    title: "This link no longer works",
    body: "It was used already, it has expired, or your password is set. Sign in if you chose a password; if not, ask for a password reset with your email, or ask the team that added you for a new link.",
    signIn: "Sign in",
    reset: "Reset my password",
  },
  done: { title: "Your password is saved", body: "One more step: your username and your age.", next: "Continue" },
  password: { show: "Show", hide: "Hide", strength: "Strength", levels: ["Too weak", "Weak", "Fair", "Good", "Strong"] as const },
  refusals: {
    not_found: "This hub has no accounts of its own",
    not_from_this_hub: "Only from this hub's own page",
    invalid_request: "That was not understood",
    invalid_link: "This link no longer works",
    issuer_unavailable: "The hub could not reach its store",
    password_short: "That password is too short",
    password_weak: "Choose a harder password",
  } as Record<string, string>,
  paths: { signIn: "/auth/login", reset: "/reset" },
};

/** `text` with `{n}` as `n`. */
export const withMin = (text: string, n: number) => text.replace("{n}", String(n));
