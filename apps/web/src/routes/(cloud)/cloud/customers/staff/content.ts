// Every word Cloud Admin › Customers › Staff shows (ui.md U8). The people, their roles and the links
// are the engine's (`authz_staff_get`, `authz_grant`, `authz_revoke`, `tenancy_role_link_make`);
// these are the words around them. `refusals` is checked against the codes those endpoints declare.

const when = new Intl.DateTimeFormat("en", { dateStyle: "medium", timeStyle: "short", timeZone: "UTC" });

export const content = {
  title: "Staff",
  /** After the page's name in the browser's tab. */
  product: "Cloud Admin",
  summary: "Who helps you run the service, and the roles each one holds.",
  how: "How this works",
  help: [
    "A role says what a person may see and change here; the Roles page says what each one allows. Give a role for good, or until a day: on that day it stops by itself.",
    "To add someone, make a link and send it to them. It works once, for a few minutes: they open it signed in to their own account and are on the staff. Then give them the role they need.",
    "Everyone on the staff keeps their own account and space, as a customer.",
  ],
  loading: "Reading the staff…",
  refusedTitle: "The staff could not be read",
  changeRefused: "That was not changed",
  retry: "Try again",
  goNext: "Go there",
  /** Unix seconds, as the engine keeps them. */
  time: (secs: number) => `${when.format(new Date(secs * 1000))} UTC`,
  count: (n: number) => (n === 1 ? "1 person" : `${n} people`),
  caption: "Everyone who holds a role on this hub",
  columns: { who: "Person", role: "Role", when: "Given, and until", actions: "Actions" },
  given: (by: string, when: string) => `By ${by}, ${when}`,
  until: (when: string) => `Until ${when}`,
  you: "you",
  server: "the server",
  forGood: "For good",
  ranOut: (when: string) => `Ran out ${when}`,
  remove: "Take away",
  removeLabel: (name: string, role: string) => `Take away the ${role} role from ${name}`,
  removing: "Taking away…",
  empty: {
    title: "Nobody holds a role yet",
    body: "Make a link below and send it to the person who should help you.",
  },
  viewOnly: {
    title: "View only",
    body: "Giving and taking roles needs a role with staff:manage. Ask the operator.",
  },
  give: {
    title: "Give a role",
    description: "To someone on the staff, for good or until a day.",
    person: "Person",
    role: "Role",
    roleHint: "Only roles whose permissions you hold yourself.",
    ends: "Ends on",
    endsHint: "YYYY-MM-DD, in UTC: the role stops at the end of that day. Leave it empty for good.",
    endsInvalid: "Write the day as YYYY-MM-DD, a day still to come.",
    button: "Give the role",
    giving: "Giving…",
  },
  invite: {
    title: "Add someone",
    description: "Make a one-time link and send it to them.",
    staff: "Make a Read-only link",
    operator: "Make an Admin link",
    making: "Making…",
    made: (role: string, minutes: number) => `A link for ${role}. It works once, for ${minutes} minutes.`,
    roles: { staff: "Read-only", operator: "Admin" } as Record<string, string>,
    copy: "Copy",
    copied: "Copied",
    copyFailed: "Copy it by hand; the text is selected",
  },
  done: {
    granted: "The role is given.",
    revoked: "The role is taken away.",
  },
  /** What each refusal the staff endpoints declare says, and its button. */
  refusals: {
    not_found: { title: "Not here", action: "Go to your account" },
    not_from_this_hub: { title: "Only from this hub's own pages", action: "Open Cloud Admin" },
    not_permitted: { title: "Your role does not include this", action: "Back to Cloud Admin" },
    invalid_request: { title: "That was not understood", action: "Try again" },
    unknown_role: { title: "No such role", action: "Read the staff again" },
    unknown_account: { title: "No such account", action: "Read the staff again" },
    unknown_permission: { title: "No such permission", action: "Read the staff again" },
    not_offered: { title: "Not offered to a role yet", action: "Try again" },
    invalid_role: { title: "That role is not complete", action: "Try again" },
    invalid_grant: { title: "That end is not to come", action: "Try again" },
    role_exists: { title: "That name is taken", action: "Try again" },
    role_held: { title: "Someone still holds it", action: "Try again" },
    builtin_role: { title: "Built-in roles stay as they are", action: "Try again" },
    beyond_your_permissions: { title: "Past your own permissions", action: "Try again" },
    unknown_plan: { title: "That plan is not offered", action: "Try again" },
    unknown_tenant: { title: "No such customer", action: "Try again" },
  } as Record<string, { title: string; action: string }>,
  paths: {
    staff: "/cloud/customers/staff",
    roles: "/cloud/customers/roles",
  },
};
