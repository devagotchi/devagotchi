// The words the Foundations stories show (a specimen is a story, not a screen: its words are here,
// not in a component). Plain, neutral examples, so the library names no product.

export const specimen = {
  nav: ["Overview", "Machines", "Asks"],
  action: "Deploy",
  heading: { surfaces: "Surfaces", presets: "Presets", cards: "Cards", buttons: "Buttons", fields: "Fields", badges: "Badges" },
  toast: { words: "Saved. The office machine has the new settings.", undo: "Undo" },
  card: {
    flat: { title: "office-pc", description: "Windows 11, online for 6 days", body: "Two agents are working on it.", open: "Open" },
    raised: { title: "Ready to ship", description: "Every check passed a minute ago", body: "The preview is live; nothing waits for you.", ship: "Ship it", later: "Later" },
  },
  states: { rest: "At rest", lit: "Lit (a pointer, or keyboard focus)", pressed: "Pressed", disabled: "Disabled", busy: "Busy" },
  buttonRow: [
    { tone: "accent", emphasis: "solid", label: "Approve" },
    { tone: "neutral", emphasis: "outline", label: "Edit" },
    { tone: "neutral", emphasis: "quiet", label: "Dismiss" },
    { tone: "danger", emphasis: "solid", label: "Revoke" },
    { tone: "brand", emphasis: "solid", label: "Get started" },
  ],
  fields: {
    name: { label: "Machine name", value: "office-pc" },
    hint: { label: "Where it runs", hint: "A word or two people will recognise.", value: "" },
    invalid: { label: "Port", value: "99999", error: "A port is a number from 1 to 65535." },
    disabled: { label: "Address", value: "10.0.0.12" },
  },
  badgeRow: [
    { tone: "neutral", label: "Windows" },
    { tone: "accent", label: "Yours" },
    { tone: "success", label: "Online" },
    { tone: "warning", label: "Expiring" },
    { tone: "pending", label: "Waiting" },
    { tone: "danger", label: "Failed" },
  ],
} as const;
