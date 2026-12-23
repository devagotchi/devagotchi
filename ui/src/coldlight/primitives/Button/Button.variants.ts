import type { ComponentMeta } from "../../catalog/types.ts";
import { interactions } from "../../motion/interaction.ts";

export const meta = {
  name: "Button",
  level: "primitive",
  summary: "A control that does one thing when pressed.",
  use: "Any action: save, approve, cancel, open a dialog. A screen has at most one solid accent button, its main action.",
  avoid: "Going to another page: use a link. Choosing one of several options: use Tabs or Select.",
  variants: {
    tone: {
      description: "What kind of action it is.",
      default: "neutral",
      values: {
        neutral: "An ordinary action.",
        accent: "The main action of the screen.",
        danger: "An action that destroys or refuses something: delete, revoke, deny.",
        brand: "A brand moment (ui.md U18): the passkey, a hero's call to action. The gradient, spring into mint; solid only, whatever emphasis is given.",
      },
    },
    emphasis: {
      description: "How loudly it asks to be pressed.",
      default: "outline",
      values: {
        solid: "Filled with its tone: the one action the screen is for.",
        outline: "Edged: a normal action beside others.",
        quiet: "Text only: a minor or repeated action, such as one in every row of a table.",
      },
    },
    interaction: {
      description:
        "How it answers a hand (motion/interaction.ts): under a pointer or focus the label lights, then the icon; pressed, the surface sinks and a wave spreads from where it was pressed. Chosen from what it is when not given: a toggle (pressed given), caution (danger), commit (solid), otherwise tap.",
      default: "tap",
      values: {
        tap: interactions.tap.purpose,
        commit: interactions.commit.purpose,
        go: interactions.go.purpose,
        toggle: interactions.toggle.purpose,
        caution: interactions.caution.purpose,
      },
    },
  },
  props: [
    { name: "children", type: "Snippet", required: true, description: "The label: a verb for what it does (Save, Approve)." },
    { name: "tone", type: "'neutral' | 'accent' | 'danger' | 'brand'", description: "See the tone variants." },
    { name: "emphasis", type: "'solid' | 'outline' | 'quiet'", description: "See the emphasis variants." },
    { name: "busy", type: "boolean", description: "The action is running: the button is disabled and says so to screen readers." },
    { name: "icon", type: "LucideIcon", description: "An icon beside the label (from @lucide/svelte): it lights a beat after the label." },
    { name: "iconAt", type: "'start' | 'end'", description: "Which side of the label the icon is on; start unless an arrow that leads on (end)." },
    { name: "interaction", type: "'tap' | 'commit' | 'go' | 'toggle' | 'caution'", description: "See the interaction variants; chosen from the others when not given." },
    { name: "pressed", type: "boolean", description: "Makes it a toggle that is on or off, said to screen readers (aria-pressed)." },
    { name: "state", type: "'lit' | 'focus' | 'pressed'", description: "Draws it lit, focused or held down without a hand, so a story or a screenshot shows every state at once. Never on a screen a person uses." },
    { name: "disabled", type: "boolean", description: "The action cannot run now. Say why nearby." },
    { name: "type", type: "'button' | 'submit' | 'reset'", description: "Defaults to button; a form's own button is submit." },
    { name: "onclick", type: "(event: MouseEvent) => void", description: "What pressing it does." },
  ],
  a11y: "A native <button>: Enter and Space press it, and it is labelled by its text; its icon is hidden from screen readers. When busy it carries aria-busy, a toggle aria-pressed. Keyboard focus lights it as a pointer does. Every colour it takes, at rest and lit, is data (tokens/component/button.tokens.json) and the token build checks each label (4.5:1) and icon (3:1) on its surface, in light and dark. It is at least 48 dp in both directions, and nothing moves under reduced motion.",
  example: '<Button tone="accent" emphasis="solid" icon={Check} onclick={save}>Save</Button>',
} as const satisfies ComponentMeta;

export type ButtonTone = keyof typeof meta.variants.tone.values;
export type ButtonEmphasis = keyof typeof meta.variants.emphasis.values;

/** The states a button can be drawn in without a hand (ADR 0016 point 1): under a pointer (lit),
 *  under keyboard focus (focus: lit, with its ring), and held down (pressed). Rest, disabled and busy
 *  are its own props. */
export type ButtonState = "lit" | "focus" | "pressed";
