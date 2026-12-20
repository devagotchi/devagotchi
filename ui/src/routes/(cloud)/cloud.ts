// The words of Cloud Admin's shell (ui.md U8): its name, its menu and the way back. The pages'
// own words are in cloud/content.ts.
export const cloud = {
  title: "Cloud Admin",
  intro: "Run Devagotchi as a service",
  menu: "Cloud Admin sections",
  pagesOf: (section: string) => `${section} pages`,
  you: "You",
  yourMenu: "Your menu",
  close: "Close",
  signOut: "Sign out",
  back: { label: "Back to my dashboard", detail: "Your machines, AI apps and activity" },
  account: "Your account",
  role: (operator: boolean) => (operator ? "Operator" : "Staff"),
  staffOnly: {
    title: "Cloud Admin is for the people who run this hub",
    body: "Your account has no role here. If you should, ask the hub's operator to add you as staff.",
  },
  opening: "Opening Cloud Admin…",
  checking: "Checking your access…",
  checkFailed: { title: "Could not check your access", retry: "Try again" },
  signInFirst: {
    title: "Sign in to Cloud Admin",
    body: "Use the account that runs this hub to manage its customers, plans and settings.",
    action: "Sign in",
  },
  needsAccess: {
    title: "Your role does not open this page",
    body: "The pages in the menu are the ones your role opens. Ask the hub's operator for more access.",
  },
  sectionsMenu: "Sections",
  paths: { home: "/home", account: "/account", signOut: "/auth/logout", signIn: "/auth/login" },
};
