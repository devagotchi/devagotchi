import type { ComponentMeta } from "../../catalog/types.ts";

export const meta = {
  name: "MarkdownEditor",
  level: "pattern",
  summary:
    "A Markdown text and how it will look: Write and Preview as two tabs, the preview drawn by whoever owns the Markdown (the engine), never by the browser.",
  use: "A long text a person writes in Markdown and publishes: a post's body, a guide, a help article, release notes. Give it the HTML the engine draws for the text (ask for it with onpreview when Preview is chosen).",
  avoid:
    "A short plain field (a title, a description): use Field. A text the browser must draw itself from Markdown: draw nothing, ask the engine (ui.md U2).",
  variants: {
    height: {
      description: "How much of the text shows before it scrolls.",
      default: "regular",
      values: {
        regular: "About fifteen lines: a help article, a post.",
        tall: "About thirty lines: a long guide.",
      },
    },
  },
  props: [
    { name: "label", type: "string", required: true, description: "What the text is (Text); the text area's name." },
    { name: "value", type: "string", description: "The Markdown. Bindable." },
    { name: "hint", type: "string", description: "What may be written, under the label (headings, lists, code, the site's pictures)." },
    { name: "error", type: "string", description: "What is wrong with it, under the text area, in the engine's words." },
    { name: "html", type: "string", description: "The preview: HTML the engine drew and escaped for this text. Shown as given; nothing in it may run." },
    { name: "words", type: "MarkdownEditorWords", required: true, description: "Its tabs' names (Write, Preview), the tabs' row name, what the preview says while it is drawn and when there is nothing to show." },
    { name: "busy", type: "boolean", description: "The preview is being drawn: the panel says so and is busy to screen readers." },
    { name: "onpreview", type: "(value: string) => void", description: "Called when Preview is chosen, with the text: ask the engine to draw it, then give the HTML back." },
    { name: "height", type: "'regular' | 'tall'", description: "See the height variants." },
  ],
  a11y: "Its tabs are the WAI-ARIA tabs pattern (Tabs): Arrow keys move between Write and Preview. The text area is labelled, its hint and error described by it (Field). The preview is a labelled region, aria-busy while it is drawn, and a polite status says when it is ready. The text is kept while previewing.",
  example: "<MarkdownEditor label={t.body} bind:value={item.body} html={preview?.html} words={t.editor} busy={previewing} onpreview={preview} />",
} as const satisfies ComponentMeta;

export type MarkdownEditorHeight = keyof typeof meta.variants.height.values;

/** Every word a MarkdownEditor says, from the screen's content.ts. */
export interface MarkdownEditorWords {
  /** The row of tabs (Text: write or preview). */
  tabs: string;
  write: string;
  preview: string;
  /** While the engine draws it (Drawing the preview…). */
  drawing: string;
  /** When the text is empty (Nothing to preview yet). */
  empty: string;
}
