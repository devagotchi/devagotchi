// Every word Cloud Admin › Settings › Sign-up fields shows (ui.md U8), in plain words for someone who
// does not code. The table, what each cell asks, why a cell is locked, the plans' names and the
// changes with who made them are the engine's (`identity_fields_get`, `identity_fields_set`); these
// are the words around them. `refusals` is checked against the codes those endpoints declare. No
// product name.

const when = new Intl.DateTimeFormat("en", { dateStyle: "medium", timeStyle: "short", timeZone: "UTC" });

export const content = {
  title: "Sign-up fields",
  summary: "What each kind of account is asked when it signs up or finishes its account: required, asked (optional), or not asked.",
  how: "How sign-up fields work",
  help: [
    "Customers are everyone with a space of their own: people who sign up, take an invite, or whom you add yourself. Staff are the owner and anyone holding a staff role.",
    "A plan's row starts as every customer's and changes only the fields you set on it. Not asked: the field is not shown and nothing typed for it is kept. Asked: it is shown and may be left empty.",
    "Some fields are locked and say why. The age keeps its ages (18, or 16 on a free plan): here you only choose whether it is asked. Reading this page needs service:read; saving needs settings:manage, and every change is on the audit chain with who made it.",
  ],
  loading: "Reading the sign-up fields…",
  refusedTitle: "The sign-up fields could not be read",
  changeRefused: "Nothing was changed",
  retry: "Try again",
  saved: (n: number) => (n === 1 ? "1 change saved. It is in force now." : `${n} changes saved. They are in force now.`),
  viewOnly: {
    title: "You can read these",
    body: "Changing them needs a role with settings:manage.",
  },
  table: {
    title: "What each kind of account is asked",
    caption: "Each field, for every customer, the customers of each plan, and staff",
    field: "Field",
    cellLabel: (field: string, row: string) => `${field}, ${row}`,
    locked: "Locked",
  },
  rows: {
    customers: "Customers",
    plan: (name: string) => `Customers on ${name}`,
    staff: "Staff",
  },
  fields: {
    first_name: "First name",
    last_name: "Last name",
    username: "Username",
    email: "Email",
    age: "Age",
  } as Record<string, string>,
  asks: {
    required: "Required",
    asked: "Asked (optional)",
    not_asked: "Not asked",
  } as Record<string, string>,
  /** A plan's cell that keeps what every customer is asked: in its choice, and in a line. */
  asCustomers: (ask: string) => `Same (${ask})`,
  asEveryCustomer: "As every customer",
  /** Why a field is locked, under its name. */
  why: {
    sign_in: "Always required: password resets and welcome links go to it, and people sign in with it.",
    both_sign_in: "Always required: people sign in with their username or their email, and every account has both.",
    staff_no_age: "Never asked of staff: your side of the service asks no customer field such as age.",
  } as Record<string, string>,
  whyLabel: (field: string) => `Why ${field} is locked`,
  actions: {
    review: "Review and save",
    discard: "Discard changes",
    count: (n: number) => (n === 1 ? "1 change not saved" : `${n} changes not saved`),
    none: "No changes yet",
  },
  preview: {
    title: "What a person sees",
    about: "The sign-up form, as it would ask the kind of account you choose, with what you have changed and not yet saved.",
    choose: "Show the form for",
    required: "Required",
    optional: "Optional",
    age: (age: number) => `Their age: ${age} or older, never a date of birth`,
    password: "Password",
    notAsked: (fields: string) => `Not asked: ${fields}.`,
    nothingHidden: "Every field is asked.",
  },
  confirm: {
    title: "Save these changes?",
    description: "They are in force the moment you save, for every account asked from then on. Accounts made already keep what they gave.",
    label: "The changes",
    line: (row: string, field: string, before: string, after: string) => `${row} · ${field}: ${before} → ${after}`,
    cancel: "Keep editing",
    confirm: "Save",
    close: "Close",
  },
  history: {
    title: "Latest changes",
    label: "The latest changes to the sign-up fields",
    line: (row: string, field: string, ask: string) => `${row} · ${field}: ${ask}`,
    by: (name: string, you: boolean) => (you ? `By you (${name})` : `By ${name}`),
    empty: "Nobody has changed them yet: every kind of account is asked what it was always asked.",
  },
  time: (at: string) => `${when.format(new Date(at))} UTC`,
  refusals: {
    not_found: { title: "Only the people who run this hub see this page" },
    not_from_this_hub: { title: "Change it from this service's own page" },
    not_permitted: { title: "Your role cannot change these" },
    invalid_request: { title: "That was not understood" },
    field_locked: { title: "That field is locked" },
    unknown_plan: { title: "The site does not offer that plan" },
    issuer_unavailable: { title: "The hub could not reach its store" },
  } as Record<string, { title: string }>,
};
