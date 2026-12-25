// Every word the welcome page shows (ui.md U8). The profile, the username's state and the
// refusals are the engine's (`identity_profile_get`, `identity_username_check`,
// `identity_profile_set`); these are the words around them. `refusals` is checked against the
// codes those endpoints declare.

export const content = {
  title: "Finish your account",
  intro: "A few things every account here says: your username, your name, your email and your age. You sign in with your username or your email.",
  loading: "Reading your account…",
  refusedTitle: "Your account could not be read",
  card: "You",
  google: { label: "Fill from Google", body: "Links your Google sign-in to this account and fills your name and email." },
  googleLinked: "Google is linked: your name and email came from it.",
  username: "Username",
  usernameHint: "3 to 32 lowercase letters, digits and dashes. You can sign in with it instead of your email.",
  checking: "Checking…",
  first: "First name",
  last: "Last name",
  /** A field this hub asks as optional (its sign-up fields). */
  optional: (label: string) => `${label} (optional)`,
  age: "Your age",
  ageHint: (age: number) => `You need to be ${age} or older for this account. We keep only your answer, never your date of birth.`,
  ages: {
    choose: "Choose one",
    eighteen_or_older: "I am 18 or older",
    sixteen_or_seventeen: "I am 16 or 17",
    under_sixteen: "I am under 16",
  },
  email: "Email",
  emailHint: "Where the hub writes to you: approvals, machines asking to join, receipts. You can sign in with it too.",
  signsIn: "You sign in with this address.",
  save: "Save and open my dashboard",
  saved: "Saved",
  signIn: "Sign in",
  /** What each refusal the profile's endpoints declare says. */
  refusals: {
    not_found: "Not here",
    not_from_this_hub: "Only from this hub's own pages",
    sign_in_required: "Sign in first",
    issuer_unavailable: "The hub could not reach its store",
    invalid_request: "That was not understood",
    invalid_username: "That is not a username",
    username_reserved: "That name is kept for the hub",
    username_taken: "That username is taken",
    invalid_name: "That name cannot be used",
    invalid_email: "That is not an email address",
    too_young: "You are under the age this account needs",
  } as Record<string, string>,
  // Where finishing goes: the hub's root, which sends each person to their own
  // place, the operator and staff to Cloud Admin and a customer to Home (launch 1.4). The hub
  // answers `/`, not the UI, so it is a full page load.
  paths: { next: "/" },
};
