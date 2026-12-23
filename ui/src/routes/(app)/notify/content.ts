// The notifications page's words (ui.md U4): plain, the person's, no product name (the hub's site
// names it). What each refusal of notify_push_* says is the hub's own message; these are the
// titles above it.

import type { PushOptInWords } from "#coldlight/patterns/PushOptIn/PushOptIn.variants.ts";

const devices = (n: number) => (n === 1 ? "1 device" : `${n} devices`);

export const push: PushOptInWords = {
  label: "Notify this device",
  checking: "Checking this device…",
  hintOn: (phones) =>
    `On. ${devices(phones)} of yours ${phones === 1 ? "gets" : "get"} them.`,
  hintOff: (phones) =>
    phones === 0
      ? "Off: turn it on to hear when your AI waits on you."
      : `Off here. ${devices(phones)} of yours ${phones === 1 ? "gets" : "get"} them.`,
  cannot: {
    hub: { title: "This hub sends no notifications", body: "Ask the hub's operator to set up push; until then, what waits for you is on Asks." },
    browser: { title: "This browser cannot get notifications", body: "Open this page in a current browser on your phone or computer to turn them on there." },
    "home-screen": {
      title: "Add this app to your Home Screen first",
      body: "On an iPhone or iPad, notifications come only to an app on the Home Screen: tap Share, then Add to Home Screen, then open it from there and come back here.",
    },
  },
  blocked: {
    title: "Notifications are blocked for this site",
    body: "Allow them in the browser's site settings (the icon beside the address), then reload this page.",
  },
  test: "Send a test approval",
  tested: (phones) => ({
    title: `Sent to ${devices(phones)}`,
    body: "It runs nothing. Answer it on your phone: the answer comes back to your approvals.",
  }),
};

export const content = {
  title: "Notifications",
  summary: "Be told when your AI needs you.",
  how: "How this works",
  help: "With notifications on, your AI keeps working while you are away: what waits for you, approvals and machines going offline reach this device, even with the app closed. A test approval runs nothing; answer it to see the way back.",
  loading: "Reading your notifications…",
  retry: "Try again",
  refusedTitle: "Your notifications could not be read",
  push,
  /** Titles over the hub's own message, by refusal code. */
  failed: {
    on: "Notifications were not turned on",
    off: "Notifications were not turned off",
    test: "The test was not sent",
  },
  refusals: {
    not_found: "This hub keeps no accounts of its own",
    not_from_this_hub: "Open this from the hub's own page",
    sign_in_required: "Sign in first",
    not_a_person: "Only your own account gets notifications",
    not_available: "Not available yet",
    issuer_unavailable: "The hub could not answer just now",
    invalid_request: "The hub could not read what this browser sent",
    push_not_set_up: "This hub sends no notifications",
    bad_subscription: "This browser's subscription did not work",
    early_access: "Your account waits to be let in",
    no_board: "Nothing to test with yet",
    no_phone: "Turn on this device first",
  } as Record<string, string>,
  phone: {
    title: "On your phone",
    body: "Add it to your Home Screen to open it like an app.",
    app: "Open the phone app",
    approvals: "Approvals and standing rules",
  },
} as const;
