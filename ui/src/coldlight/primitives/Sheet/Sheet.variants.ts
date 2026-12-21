import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "Sheet",
  level: "primitive",
  summary: "A modal panel that rises from the foot of the screen, with a handle to drag it away.",
  use: "On a phone, a short list to choose from or a small task that belongs to the screen it opens over: going somewhere (the Go-to sheet), the assistant, the actions for one row. It stays within the thumb's reach.",
  avoid:
    "A question that must be answered before going on, on any screen: use Dialog. A few links beside the button that opens them: use Popover. Long or multi-step work: give it its own page.",
  variants: {},
  props: [
    { name: "open", type: "boolean", description: "Whether it is showing. Bindable: closing it by Escape, the close button, a tap outside it or a drag down sets it to false." },
    { name: "title", type: "string", required: true, description: "The heading, and the sheet's accessible name." },
    { name: "description", type: "string", description: "One sentence under the title that says what the sheet is for; it becomes the accessible description." },
    { name: "children", type: "Snippet", required: true, description: "What it holds: a list, a search and its results, a short form." },
    { name: "closeLabel", type: "string", required: true, description: "The accessible name of the close button (Close)." },
    { name: "onclose", type: "() => void", description: "Called when the person closes it: Escape, the close button, a tap outside it, or a drag down." },
  ],
  a11y:
    "A native <dialog> opened with showModal(): it sits in the top layer, keeps focus inside, and Escape closes it; focus goes to the sheet itself, so a phone's keyboard does not rise for a field in it, and returns to what opened it when it closes. It is named by its title (aria-labelledby) and described by its description. Dragging is never the only way: the close button (48 dp), Escape and a tap outside close it too (WCAG 2.5.1). It rises on the settle spring and goes down the same way; under reduced motion it appears and goes without moving.",
  example: '<Sheet bind:open title="Go to" closeLabel="Close"><PlaceList /></Sheet>',
} as const satisfies ComponentMeta;
