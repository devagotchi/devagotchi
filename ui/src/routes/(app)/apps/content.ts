// Every word the connected apps screen (/apps) shows (ui.md U8). The apps, their switches with
// their words, and what each change recorded are the engine's (`identity_apps_list`,
// `identity_app_scopes_set`, `identity_app_end`); these are the words around them. `refusals`
// is checked against the codes the three endpoints declare by AppsView.test.ts.

const when = new Intl.DateTimeFormat("en", { dateStyle: "medium", timeStyle: "short", timeZone: "UTC" });

export const content = {
  title: "Your connected AI apps",
  intro:
    "Every AI app connected to your account, what each may do, and when its session ends. A change holds from the app's next call; ending a session makes the app connect again.",
  loading: "Reading your apps…",
  time: (rfc3339: string) => `${when.format(new Date(rfc3339))} UTC`,
  active: (at: string) => `Last active ${at}`,
  ends: (at: string) => `Its session ends ${at}`,
  noEnd: "A terminal's sign-in: it ends when it goes unused.",
  switches: (app: string) => `What ${app} may do`,
  saving: "Saving…",
  end: "End its session now",
  /** The button's name: what it shows, then whose (label in name, WCAG 2.5.3). */
  endLabel: (app: string) => `End its session now: ${app}`,
  recorded: "Recorded on your account",
  empty: {
    title: "No AI app is connected",
    body: "Connect Claude, ChatGPT, Cursor or any MCP client to this hub, and it appears here with its switches.",
    next: "Connect an AI app",
  },
  refusedTitle: "Your apps could not be read",
  changeRefused: "That change was not made",
  retry: "Try again",
  goNext: "Do that now",
  /** Each refusal the three endpoints declare: what happened, and the words of the button that does its `next`. */
  refusals: {
    not_found: { title: "This hub connects no apps to an account", action: "Open this hub" },
    not_from_this_hub: { title: "Only this hub's own pages change your apps", action: "Open this page" },
    sign_in_required: { title: "Sign in to see your connected apps", action: "Sign in" },
    invalid_request: { title: "The hub did not understand that change", action: "Start again" },
    app_not_found: { title: "That app is no longer connected", action: "Read your apps again" },
    issuer_unavailable: { title: "The hub could not reach its store", action: "Try again" },
  } as Record<string, { title: string; action: string } | undefined>,
  /** The hub's own pages this screen links to, and its own address (the engine's `APPS_PATH`). */
  paths: {
    connect: "/connect",
    here: "/apps",
  },
} as const;
