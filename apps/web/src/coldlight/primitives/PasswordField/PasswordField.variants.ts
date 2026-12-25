import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "PasswordField",
  level: "primitive",
  summary: "A labelled password input with a button that shows or hides what was typed, and, for a new password, how strong it is.",
  use: "Every password a person types: a new one (with its strength, as they type) or the one they sign in with. The hub decides; the meter only helps them choose.",
  avoid: "A secret the person pastes once and never types again, such as an API key: use Field with type password.",
  variants: {
    purpose: {
      description: "Whether the person is choosing the password or giving one they have.",
      default: "new",
      values: {
        new: "A password being chosen: its strength is drawn under it as it is typed, and the browser offers to save it.",
        current: "A password they already have: no strength, and the browser offers the saved one.",
      },
    },
  },
  props: [
    { name: "label", type: "string", required: true, description: "What the password is for (Password, The built-in account's password)." },
    { name: "value", type: "string", description: "What was typed. Bind it: bind:value." },
    { name: "words", type: "PasswordWords", required: true, description: "Its words, from the page's content.ts: show, hide, strength, and the five levels from too weak to strong." },
    { name: "min", type: "number", description: "The fewest characters the hub takes, from its API (password_min); 8 when not given." },
    { name: "known", type: "string[]", description: "What the hub knows of the person (their username, their email): a password made of them scores too weak." },
    { name: "hint", type: "string", description: "How to choose it. Read out after the label." },
    { name: "error", type: "string", description: "Why the hub refused it, from the API's refusal." },
    { name: "purpose", type: "'new' | 'current'", description: "See the purpose variants." },
    { name: "required", type: "boolean", description: "The form cannot be sent without it." },
  ],
  a11y: "A native password <input> with a <label> bound to it. The show/hide control is a real button with aria-pressed and aria-controls, so a screen reader says whether the password is shown; it never takes the input's focus away. The strength is a role=meter with its level in words (aria-valuetext), and the level is also written, so colour is never the only sign. The hint, the error and the strength are linked with aria-describedby.",
  example: '<PasswordField label="Password" words={content.password} min={answer.password_min} known={[username, email]} bind:value={password} />',
} as const satisfies ComponentMeta;

export type PasswordPurpose = keyof typeof meta.variants.purpose.values;

/** Every word the field shows: the page passes them from its content.ts (ui.md U8). */
export interface PasswordWords {
  show: string;
  hide: string;
  strength: string;
  /** From 0, too weak to take, to 4, strong. */
  levels: readonly [string, string, string, string, string];
}
