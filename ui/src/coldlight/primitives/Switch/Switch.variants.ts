import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Switch",
  level: "primitive",
  summary: "Turns one thing on or off.",
  use: "A setting with two states that a person flips, in a settings group or on its own: notifications for this phone, a feature, a rule. The words say what is on when it is on.",
  avoid:
    "Choosing several items from a list: use checkboxes. Choosing one of several options: use Tabs or Select. An action that runs once (Send, Delete): use a Button. A toolbar toggle beside other buttons: use a Button with pressed.",
  variants: {
    position: {
      description: "Which way it is, from checked: it is not chosen. Each position's colours are data (tokens/component/switch.tokens.json).",
      default: "off",
      values: {
        off: "Off: a soft track with a muted edge, the knob at the start.",
        on: "On: the track filled in the action colour, the knob at the end with a check on it.",
      },
    },
  },
  props: [
    { name: "label", type: "string", required: true, description: "What it turns on, in a few words (Notifications on this phone); it names the switch to screen readers." },
    { name: "checked", type: "boolean", description: "Whether it is on; bindable." },
    { name: "hint", type: "string", description: "What being on means, or why it cannot change now; read with it by screen readers." },
    { name: "busy", type: "boolean", description: "The change is being made: it cannot be flipped again until it is done, and says so." },
    { name: "disabled", type: "boolean", description: "It cannot change now. Say why in the hint." },
    { name: "name", type: "string", description: "In a native form, the field it sends: on or off." },
    { name: "onchange", type: "(checked: boolean) => void", description: "Called with the new position each time it is flipped." },
  ],
  a11y: "A native <button> with role switch and aria-checked, labelled by its words; the whole row is the target, at least 48 dp high. Enter and Space flip it, and keyboard focus lights it as a pointer does. Its hint is its description. The position is never colour alone: the knob moves to the other end and a check appears on it. Every colour it takes is data (tokens/component/switch.tokens.json), and the token build checks its edge on the page and its knob on its track (3:1), and its mark on its knob, in light and dark. Under reduced motion the knob does not slide or float; it is at its end at once.",
  example: '<Switch label="Notifications on this phone" bind:checked={on} hint="Approvals reach this phone." />',
} as const satisfies ComponentMeta;

export type SwitchPosition = keyof typeof meta.variants.position.values;
