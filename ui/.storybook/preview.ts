import type { Preview } from "@storybook/sveltekit";
import "../src/coldlight/tokens/build/tokens.css";
// The page as the app has it: the canvas, never Storybook's white or black frame (U17).
import "../src/coldlight/base.css";

/** Every story renders in both themes, and an accessibility failure fails the story (U7, U13). */
const preview: Preview = {
  globalTypes: {
    theme: {
      description: "ColdLight theme",
      toolbar: { title: "Theme", items: ["light", "dark"], dynamicTitle: true },
    },
  },
  initialGlobals: { theme: "light" },
  decorators: [
    (story, context) => {
      // The page's mode, as data-mode sets it on any element (ui.md U20).
      document.documentElement.dataset.mode = String(context.globals.theme ?? "light");
      return story();
    },
  ],
  parameters: { a11y: { test: "error" } },
};

export default preview;
