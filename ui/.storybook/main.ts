import type { StorybookConfig } from "@storybook/sveltekit";

const config: StorybookConfig = {
  stories: ["../src/**/*.stories.svelte"],
  // addon-vitest runs every story as a test (vite.config.ts, the stories projects; ADR 0018).
  addons: ["@storybook/addon-svelte-csf", "@storybook/addon-a11y", "@storybook/addon-vitest"],
  framework: { name: "@storybook/sveltekit", options: {} },
  core: { disableTelemetry: true },
};

export default config;
