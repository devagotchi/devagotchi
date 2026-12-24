import type { ComponentMeta } from "../../catalog/types.ts";

/** One place the menu goes. `switch` marks the move between views (Cloud Admin, back to the dashboard). */
export interface UserMenuItem {
  label: string;
  href: string;
  /** A move to another view of the product, shown apart from the plain links. The browser loads
   * it from the hub, which sends it to the view's own host (the operations panel on `ops.`, the
   * app on `app.`): it never opens inside the view it leaves. */
  switch?: boolean;
  /** One line under the label (Run the service: customers, plans, settings). */
  detail?: string;
}

export const meta = {
  name: "UserMenu",
  level: "pattern",
  summary:
    "Who is signed in, as an avatar at the top right that opens their menu: which view they are in, their account, the other view their role allows (Cloud Admin, or back to their dashboard), and signing out.",
  use: "Once, at the end of an app shell's top bar, for whoever is signed in.",
  avoid:
    "Navigation within a view (use the view's own menu or tabs), or anyone signed out (show a Sign in link).",
  variants: {
    view: {
      description:
        "Which view the shell is: the avatar's ring says so, so a person always knows where they are.",
      default: "customer",
      values: {
        customer: "The person's own dashboard.",
        admin: "Cloud Admin: running the service.",
      },
    },
  },
  props: [
    {
      name: "name",
      type: "string",
      required: true,
      description: "Who is signed in, as the hub knows them.",
    },
    {
      name: "role",
      type: "string",
      required: true,
      description: "Their role in words (Operator, Staff, Customer).",
    },
    {
      name: "label",
      type: "string",
      required: true,
      description: "What the avatar button opens (Your menu); its accessible name is this, then the initials it shows (Your menu, JE).",
    },
    {
      name: "closeLabel",
      type: "string",
      required: true,
      description: "The accessible name of the menu's close button (Close).",
    },
    {
      name: "items",
      type: "UserMenuItem[]",
      required: true,
      description:
        "Where the menu goes, in order; a `switch` item is the move to another view.",
    },
    {
      name: "signOut",
      type: "{ label; action }",
      description: "The sign-out button and the address its form posts to.",
    },
    {
      name: "view",
      type: "'customer' | 'admin'",
      description: "See the view variants.",
    },
    {
      name: "side",
      type: "'below' | 'above'",
      description: "Where the menu opens: above the avatar at the foot of a side menu, so it stays on the screen.",
    },
    {
      name: "here",
      type: "string",
      description:
        "Which view they are in, in words, under their role (In your dashboard, In Cloud Admin): the ring says it too, and colour is never the only sign.",
    },
  ],
  a11y: "A Popover: the avatar is a button named by its label that says whether the menu is open; the menu is a non-modal dialog titled by the person's name, closed with Escape. Its places are plain links, and signing out is a form's button, so it works without script.",
  example:
    '<UserMenu name="Jesse" role="Operator" label="Your menu" closeLabel="Close" items={[{ label: "Cloud Admin", href: "/cloud", switch: true }]} />',
} as const satisfies ComponentMeta;

export type UserMenuView = keyof typeof meta.variants.view.values;

/** The avatar's letters: the first letters of the first two words of a name, or of the name alone. */
export function initialsOf(name: string): string {
  const words = name.trim().split(/\s+/).filter(Boolean);
  const letters = words.length > 1 ? [words[0], words[1]] : [words[0] ?? "?"];
  return (
    letters
      .map((word) => Array.from(word ?? "")[0] ?? "")
      .join("")
      .toUpperCase()
      .slice(0, 2) || "?"
  );
}
