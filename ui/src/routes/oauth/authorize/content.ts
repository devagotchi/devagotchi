// Every word the approval screen (/oauth/authorize) shows (ui.md U8). The app, the account, the
// switches with their tooltips, what the app can never do and the lengths offered are the
// engine's (`identity_consent_get`); these are the words around them. `refusals` is checked
// against the codes the endpoint declares by ApproveView.test.ts.

export const content = {
  title: "Connect an app",
  loading: "Reading what the app asks for…",
  heading: (app: string) => `Connect ${app}?`,
  intro: (app: string, account: string) =>
    `${app} asks to use this hub as ${account}: what you leave on below, on the machines you reach, for as long as you choose. Then it stops and asks you to sign in again; you can disconnect it sooner from your connected apps.`,
  newAccount: "your new account",
  sendsBack: (origin: string) => `It sends you back to ${origin}.`,
  switches: {
    legend: (app: string) => `What may ${app} do?`,
    hint: "Each switch starts on. Turn off what it should not do; you can change this later.",
  },
  never: {
    label: "What it can never do",
    title: "Whatever the switches say",
    close: "Close",
  },
  session: {
    legend: (app: string) => `How long may ${app} work for you?`,
    hours: (hours: number) => (hours === 1 ? "1 hour" : `${hours} hours`),
  },
  approve: "Connect",
  deny: "Cancel",
  sending: "Connecting…",
  newAccountNote:
    "You have no account here yet: pressing Connect makes yours, with a space of its own and nothing to fill in. Secure it afterwards with a passkey on your account page. Until you do, it lives in this browser and the apps you connect, and nothing can recover it.",
  haveAccount: "Have an account already?",
  signIn: "Sign in first",
  refusedTitle: "This connection request cannot be approved",
  retry: "Try again",
  goNext: "Do that now",
  backToApp: "Back to the app",
  /** Each refusal the endpoint declares: what happened, and the words of the button that does its `next`. */
  refusals: {
    not_found: { title: "This hub does not connect AI apps itself", action: "Open this hub" },
    client_unknown: { title: "The app asking is not registered with this hub", action: "Back to the app" },
    redirect_unregistered: { title: "The app's return address is not one it registered", action: "Back to the app" },
    unsupported_response_type: { title: "The app asked in a way this hub does not support", action: "Back to the app" },
    invalid_request: { title: "The app's request is missing something", action: "Back to the app" },
    invalid_target: { title: "The app asked for access to something other than this hub", action: "Back to the app" },
    sign_in_required: { title: "Sign in to connect this app", action: "Sign in" },
    issuer_unavailable: { title: "The hub could not check your sign-in", action: "Try again" },
  } as Record<string, { title: string; action: string } | undefined>,
} as const;
