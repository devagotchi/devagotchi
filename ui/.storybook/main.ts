import type { StorybookConfig } from "@storybook/sveltekit";
import { mergeConfig } from "vite";
import { CSS_TARGETS } from "../scripts/css-targets.ts";

const config: StorybookConfig = {
  stories: ["../src/**/*.stories.svelte"],
  // addon-vitest runs every story as a test (vite.config.ts, the stories projects; ADR 0018).
  addons: ["@storybook/addon-svelte-csf", "@storybook/addon-a11y", "@storybook/addon-vitest"],
  framework: { name: "@storybook/sveltekit", options: {} },
  core: { disableTelemetry: true },
  // Storybook's builder sets its own build options and drops the app's cssTarget: the same browsers
  // as the app (scripts/css-targets.ts), so light-dark() is not polyfilled and scopes can flip mode.
  viteFinal: (config) => mergeConfig(config, { build: { cssTarget: CSS_TARGETS } }),
};

export default config;
