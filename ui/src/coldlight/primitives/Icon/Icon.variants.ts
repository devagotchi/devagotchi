import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Icon",
  level: "primitive",
  summary: "A small line drawing beside words: one of Lucide's icons, drawn in the colour of the text around it.",
  use: "Beside a label that names the same thing (a button's action, a menu item, a list row), so the eye finds it faster. Its colour follows the text, so a control lights it as it lights its label.",
  avoid: "Standing alone as the only sign of what something does: give the control words, or give the icon a label. Pictures that explain (use Visual).",
  variants: {},
  props: [
    { name: "of", type: "LucideIcon", required: true, description: "Which icon: a component from @lucide/svelte, such as ArrowRight or Check." },
    { name: "label", type: "string", description: "What it means, when nothing beside it says so: it is then announced as an image. Without it, it is hidden from screen readers." },
  ],
  a11y: "Hidden from screen readers (aria-hidden) when it sits beside words that say the same; with a label it is an image with that name. Its strokes are the text colour, so they keep the text's contrast.",
  example: '<Icon of={ArrowRight} />',
} as const satisfies ComponentMeta;
