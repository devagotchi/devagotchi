import type { Preview } from "@storybook/sveltekit";
import "../src/coldlight/tokens/build/tokens.css";
// The page as the app has it: the canvas, never Storybook's white or black frame (U17).
import "../src/coldlight/base.css";
import { typeSets } from "../src/coldlight/tokens/build/fonts.ts";
import { modes, storyFont, viewports } from "../src/coldlight/testing/story-matrix.ts";

/** Every story renders in both modes and at a phone's width and a computer's (story-matrix.ts). In
 *  the story run (`npm run test-stories`, ADR 0018), drawn in each pair, an accessibility failure
 *  fails the story, and so does a layout that scrolls sideways or draws two things over each other
 *  (U7, U13, Q16). */
const preview: Preview = {
  globalTypes: {
    theme: {
      description: "ColdLight theme",
      toolbar: { title: "Theme", items: [...modes], dynamicTitle: true },
    },
    font: {
      description: "ColdLight type set",
      toolbar: {
        title: "Font",
        items: typeSets.map((set) => ({ value: set.name, title: set.label, right: set.name })),
        dynamicTitle: true,
      },
    },
  },
  // The type set the story run draws in, Inter from the repository, so what Storybook shows first is
  // what the run checked (story-matrix.ts); the toolbar draws a story in any other.
  initialGlobals: { theme: "light", font: storyFont },
  decorators: [
    (story, context) => {
      // The page's mode, as data-mode sets it on any element (ui.md U20).
      document.documentElement.dataset.mode = String(context.globals.theme ?? "light");
      document.documentElement.dataset.font = String(context.globals.font ?? storyFont);
      return story();
    },
  ],
  parameters: { a11y: { test: "error" }, viewport: { options: viewports } },
  // The layout check (src/coldlight/testing/layout.ts), after the play function, in the story run
  // only: the Vitest addon sets VITEST_STORYBOOK there, and Storybook itself leaves it unset.
  afterEach: async () => {
    if (import.meta.env.VITEST_STORYBOOK === undefined) return;
    const { checkLayout } = await import("../src/coldlight/testing/layout.ts");
    await checkLayout(window);
  },
};

export default preview;
