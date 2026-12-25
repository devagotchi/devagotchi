// Every word the sign-up page shows (ui.md U8), in plain words. The rule, the age and the refusals
// are the engine's (`identity_sign_up_get`, `identity_invite_check`, `identity_sign_up`); these are
// the words around them. No product name: the hub's site names it.

export const content = {
  title: "Make your account",
  summary: "One form: who you are, how you sign in, and your age.",
  loading: "Reading how this hub takes new accounts…",
  refusedTitle: "This page could not be read",
  retry: "Try again",
  card: "You",
  rule: {
    open: "Anyone can make an account here.",
    early_access: "New accounts wait to be let in. With an invite code you are let in at once.",
    closed: "New accounts need an invite code. Ask whoever runs this hub for one.",
  } as Record<string, string>,
  none: {
    title: "Nobody signs up here now",
    body: "This hub takes no new sign-ups, with an invite or without. Sign in if you have an account, or ask whoever runs it.",
  },
  invite: "Invite code",
  inviteHint: "From the link or the message you were sent. Leave it empty if you have none.",
  inviteRequired: "Needed here: sign-ups are by invite only.",
  inviteLive: "This invite works.",
  inviteGives: (plan: string) => `It puts you on the ${plan} plan.`,
  inviteGrant: (cohort: string) => `It comes with an early-adopter offer (${cohort}).`,
  inviteDead: "That invite is not one this hub made, or it was used up, expired or revoked.",
  inviteFor: (email: string) => `For ${email}.`,
  receives: "What you receive",
  offers: "Your offers",
  /** The friendly address an invite proposed was taken, or its plan no longer includes one. */
  addressGone: (address: string) => `The address this invite proposed, ${address}, cannot be yours now: your space gets an address of its own when you accept.`,
  /** An invite to an address that has an account here: taken into that account. */
  yours: {
    title: "This invite is for your account",
    body: "Accept it and its plan and offers go to your own space.",
    accept: "Accept into my account",
  },
  signInFirst: {
    title: "This invite is for an account you have here",
    body: "Sign in to that account, then open the invite's link again to accept it.",
  },
  check: "Check the code",
  first: "First name",
  last: "Last name",
  /** A field this hub asks as optional (its sign-up fields). */
  optional: (label: string) => `${label} (optional)`,
  username: "Username",
  usernameHint: "3 to 32 lowercase letters, digits and dashes. You can sign in with it.",
  email: "Email",
  emailHint: "You can sign in with it too. We write to you here.",
  password: "Password",
  passwordHint: "At least {n} characters. A short sentence you will remember works well.",
  age: "Your age",
  ageHint: (age: number) => `You need to be ${age} or older for this account. We keep only your answer, never your date of birth.`,
  ages: {
    choose: "Choose one",
    eighteen_or_older: "I am 18 or older",
    sixteen_or_seventeen: "I am 16 or 17",
    under_sixteen: "I am under 16",
  },
  submit: "Make my account",
  haveOne: "Have an account already?",
  signIn: "Sign in",
  made: {
    title: "Your account is ready",
    in: "Taking you in…",
    waiting: "You are on the waiting list. We let you know when you are in.",
    open: "Open my home",
    /** Over what became of the friendly address: given, or kept as it was. */
    given: "Your own address",
    kept: "Your address",
  },
  password_: { show: "Show", hide: "Hide", strength: "Strength", levels: ["Too weak", "Weak", "Fair", "Good", "Strong"] as const },
  /** What each refusal the sign-up's endpoints declare is called. */
  refusals: {
    not_found: "This hub has no accounts of its own",
    not_from_this_hub: "Only from this hub's own page",
    invalid_request: "That was not understood",
    issuer_unavailable: "The hub could not reach its store",
    invalid_username: "That is not a username",
    username_reserved: "That name is kept for the hub",
    username_taken: "That username is taken",
    invalid_email: "That is not an email address",
    email_taken: "That email already has an account",
    invalid_name: "That name cannot be used",
    too_young: "You are under the age this account needs",
    password_short: "That password is too short",
    password_weak: "Choose a harder password",
    sign_up_closed: "Sign-ups are by invite only",
    invite_invalid: "That invite does not work",
    invite_for_another: "This invite was sent to another address",
    sign_in_required: "Sign in first",
  } as Record<string, string>,
  paths: { signIn: "/auth/login" },
};

/** `text` with `{n}` as `n`. */
export const withMin = (text: string, n: number) => text.replace("{n}", String(n));
