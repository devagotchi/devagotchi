// Every word the claim page shows (ui.md U8), in plain words for someone who does not code. The
// states and the refusals are the engine's (`identity_claim_get`, `identity_claim`,
// `identity_master_make`); these are the words around them. No product name: the hub's site names
// it, so one build serves any brand.

export const content = {
  title: "Claim your hub",
  summary: "Two steps and it is yours: a password for the hub's built-in account, then your own account.",
  loading: "Reading where this hub stands…",
  refusedTitle: "This page could not be read",
  retry: "Try again",
  steps: { label: "Your progress", one: "Step 1 of 2: the built-in password", two: "Step 2 of 2: your own account" },
  open: {
    card: "Set the built-in password",
    intro:
      "This hub has a built-in account, with the username admin. Choose its password now: it is how you get back in if your own account is ever lost or locked. Keep it somewhere safe, such as a password manager.",
    why: "Why two accounts?",
    whyBody:
      "Your own account is the one you use every day. The built-in account is the spare key: only this password opens it, and only the server it runs on can reset it.",
    code: "Claim code",
    codeHint: "It came with the link you opened. If you typed the address yourself, paste the code from the link here.",
    password: "Built-in account password",
    passwordHint: "At least {n} characters. A short sentence you will remember works well.",
    submit: "Save the password and continue",
  },
  mail: {
    card: "No link, or it expired?",
    intro: (minutes: number) =>
      `We can email a fresh claim link to the address this hub was installed with, and only to it. It works for ${minutes} minutes, and any link you already have keeps working too.`,
    submit: "Email me a fresh claim link",
    sentTitle: "Check your email",
    sent: (minutes: number) =>
      `If this hub has an owner address, a link is on its way. It works for ${minutes} minutes; the first link used claims the hub and ends the rest. Nothing arrived? Look in your spam folder.`,
    cannotTitle: "This hub cannot email you a link",
    needs: {
      owner_email:
        "It was installed without its owner's email address. What it needs: the email address of whoever installed it. Ask them, or the AI that installed it, for a fresh link, or to add that address.",
      mail: "It cannot send email yet. What it needs: a mail account to send from. Ask whoever installed it, or the AI that did, for a fresh link, or to connect a mail account.",
      both: "It was installed without its owner's email address, and it cannot send email yet. What it needs: both. Ask whoever installed it, or the AI that did, for a fresh link.",
    },
    forServer: "For whoever runs its server",
    forServerBody:
      "Run install.sh again with --owner-email and the owner's address (a re-run keeps everything else), and connect a mail account on the server with the hub's providers connect smtp command, then restart the hub. Or print a fresh link there now with the hub's claim-link --new command.",
  },
  master: {
    card: "Make your own account",
    intro: "This is you: you sign in with your username or your email, and the password you choose here.",
    username: "Username",
    usernameHint: "3 to 32 lowercase letters, digits and dashes.",
    email: "Email",
    emailHint: "Where the hub writes to you. You can also sign in with it.",
    first: "First name",
    last: "Last name",
    password: "Your password",
    passwordHint: "At least {n} characters, different from the built-in one.",
    age: "Your age",
    ageHint: "You need to be 18 or older to run a hub. We only keep your answer, never your date of birth.",
    ages: {
      choose: "Choose one",
      eighteen_or_older: "I am 18 or older",
      sixteen_or_seventeen: "I am 16 or 17",
      under_sixteen: "I am under 16",
    },
    submit: "Make my account",
    later: "After this you can add a passkey or an authenticator from your home page.",
  },
  made: { title: "Your account is ready", body: "Taking you to your hub…" },
  done: {
    title: "This hub is claimed",
    body: "It has an owner already. If that is you, sign in with your username or email.",
    signIn: "Sign in",
  },
  notHere: {
    title: "This hub is set up from its server",
    body: "Its owner was chosen when it was installed, so it is not claimed here. Sign in, or ask whoever installed it.",
  },
  password: {
    show: "Show",
    hide: "Hide",
    strength: "Strength",
    levels: ["Too weak", "Weak", "Fair", "Good", "Strong"] as const,
  },
  /** What each refusal the claim's endpoints declare is called. */
  refusals: {
    not_found: "This hub has no accounts of its own",
    not_from_this_hub: "Only from this hub's own page",
    invalid_request: "That was not understood",
    wrong_code: "That claim code is not the live one",
    claimed: "This hub is claimed already",
    not_here: "Not claimed in a browser",
    password_short: "That password is too short",
    password_weak: "Choose a harder password",
    issuer_unavailable: "The hub could not reach its store",
    invalid_username: "That is not a username",
    username_reserved: "That name is kept for the hub",
    username_taken: "That username is taken",
    invalid_email: "That is not an email address",
    email_taken: "That email already has an account",
    invalid_name: "That name cannot be used",
    too_young: "You are under the age this needs",
    sign_in_required: "Sign in as the built-in account first",
    not_builtin: "Only right after the claim",
    owner_exists: "This hub has its account already",
    no_owner_email: "No owner address to email",
    no_mail: "This hub cannot send email",
    already_sent: "A link is already on its way",
    rate_limited: "Asked too often",
    mail_failed: "The email was not sent",
  } as Record<string, string>,
  /** Where finishing goes, and where to sign in: the hub answers both, so full page loads. */
  paths: { signIn: "/auth/login" },
};

/** `text` with `{n}` as `n`. */
export const withMin = (text: string, n: number) => text.replace("{n}", String(n));
