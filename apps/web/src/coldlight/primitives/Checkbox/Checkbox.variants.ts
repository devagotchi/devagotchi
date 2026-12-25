import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Checkbox",
  level: "primitive",
  summary: "Chooses one thing, among others or on its own, before a form or a confirmation is sent.",
  use: "A choice that takes effect only when the person sends what it belongs to: which of several items to include, or agreeing to one consequence a confirmation names (Replace what app.example.com points at now). Its words say what ticking it chooses.",
  avoid:
    "A setting that takes effect the moment it is flipped: use Switch. Choosing one of several options: use Tabs or Select. An action that runs once: use a Button.",
  variants: {
    words: {
      description: "Whether its words are seen beside the box. They always name it to screen readers.",
      default: "shown",
      values: {
        shown: "The box with its words beside it: a choice in a form or a confirmation.",
        hidden: "The box alone, its words read only by screen readers: a row's box in a table, whose row says what it chooses (Choose acme). It keeps its 48 dp target.",
      },
    },
  },
  props: [
    { name: "label", type: "string", required: true, description: "What ticking it chooses, in a few words; it names the checkbox to screen readers, and pressing the words ticks it too." },
    { name: "checked", type: "boolean", description: "Whether it is ticked; bindable. Unticked unless given." },
    { name: "indeterminate", type: "boolean", description: "Some of what it stands for are ticked and some are not, as a box that chooses every row when only some are chosen: it shows a dash and says mixed. Bindable; ticking it clears it." },
    { name: "words", type: "'shown' | 'hidden'", description: "See the words variants." },
    { name: "hint", type: "string", description: "What ticking it means or causes, under the label; read with it by screen readers." },
    { name: "disabled", type: "boolean", description: "It cannot change now. Say why in the hint." },
    { name: "name", type: "string", description: "In a native form, the field it sends when ticked." },
    { name: "value", type: "string", description: "In a native form, what it sends when ticked (on unless given)." },
    { name: "onchange", type: "(checked: boolean) => void", description: "Called with the new state each time it is ticked or unticked." },
  ],
  a11y: "A native <input type=checkbox> inside its <label>: Space ticks it, Tab reaches it, and a screen reader says its words (seen or, with words hidden, unseen) (aria-labelledby, so the hint is not part of its name) and whether it is ticked, or mixed when indeterminate. The whole row, box and words, is the target, at least 48 dp high. Its hint is its description (aria-describedby). The tick is drawn by the browser in the action colour, so it follows light, dark, more contrast and forced colours; keyboard focus shows the page's focus ring.",
  example: '<Checkbox label="Replace what app.example.com points at now" bind:checked={replace} hint="It moves app.example.com to this server." />',
} as const satisfies ComponentMeta;

export type CheckboxWords = keyof typeof meta.variants.words.values;
