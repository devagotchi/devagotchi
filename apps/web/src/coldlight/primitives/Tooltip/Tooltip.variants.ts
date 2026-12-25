import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Tooltip",
  level: "primitive",
  summary: "A short hint about a control, shown while the pointer is over it or it has keyboard focus.",
  use: "One plain sentence that explains a control a person may not understand from its label alone: what a switch allows, what a term means. The same words are read to a screen reader as the control's description.",
  avoid:
    "Anything a person must read to go on, or anything only a tooltip says: put it on the page, or in a Popover a person opens. More than a sentence or two, or anything with a link or a button in it: use Popover. A touch screen has no hover, so the hint must never be the only place the information lives.",
  variants: {
    placement: {
      description: "Which side of the control the hint appears on.",
      default: "above",
      values: {
        above: "Over the control: the usual place, clear of the finger or pointer below.",
        below: "Under the control: when the control sits at the top of a screen or a dialog.",
      },
    },
  },
  props: [
    { name: "text", type: "string", required: true, description: "The hint: one plain sentence, from content or from the API." },
    {
      name: "children",
      type: "Snippet<[{ 'aria-describedby': string }]>",
      required: true,
      description: "The focusable control the hint is about. Spread the attributes it is given onto it, so the hint describes it.",
    },
    { name: "placement", type: "'above' | 'below'", description: "See the placement variants." },
  ],
  a11y:
    "The hint is an element with role=tooltip that describes its control (aria-describedby), so a screen reader reads it whether or not it is showing. It shows on pointer hover and on keyboard focus, stays while the pointer moves onto it, and Escape hides it without moving focus (WCAG 1.4.13). It never takes focus itself.",
  example:
    '<Tooltip text={scope.tip}>{#snippet children(hint)}<input type="checkbox" {...hint} />{/snippet}</Tooltip>',
} as const satisfies ComponentMeta;

export type TooltipPlacement = keyof typeof meta.variants.placement.values;
