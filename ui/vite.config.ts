import adapter from "@sveltejs/adapter-static";
import { sveltekit } from "@sveltejs/kit/vite";
import { svelteTesting } from "@testing-library/svelte/vite";
import { defineConfig } from "vitest/config";

// The whole product on this machine (scripts/dev.sh): with DEVAGOTCHI_DEV_HUB set to a local hub,
// `vite dev` shows the app's pages with live reload and passes everything the hub serves itself
// (its API, sign-in, its own pages, MCP, the machines' link) through to that hub. The hub's
// public_url is this dev server, so its redirects and links come back here.
const hub = process.env.DEVAGOTCHI_DEV_HUB;
// Every first path segment the hub's router serves (engine/hub/src), and "/" (the landing page).
const HUB_PATHS =
  "^/(api|app|admin|orgs|assets|auth|oauth|machines|operator|go|approvals|push|account|passkey|join|v2|user|oidc|" +
  "login|healthz|add|\\.well-known|token|terms|sw\\.js|support|sitemap\\.xml|signed-out|signals|robots\\.txt|" +
  "privacy|owner|offers|mcp|manifest\\.webmanifest|llms\\.txt|llms-full\\.txt|link|invite|ingest|docs|dist|device|" +
  "claim|billing|authorize|add\\.ps1)(/|\\?|$)|^/$";
// Pages under those segments that are this app's own when opened (the hub posts their forms).
const APP_PAGES = /^\/(machines\/add|account\/move-guest|oauth\/authorize)(\?|$)/;

export default defineConfig({
  server: hub
    ? {
        port: 5173,
        strictPort: true,
        proxy: {
          [HUB_PATHS]: {
            target: hub,
            ws: true,
            bypass: (req) => (req.method === "GET" && APP_PAGES.test(req.url ?? "") ? req.url : undefined),
          },
        },
      }
    : undefined,
  plugins: [
    // The hub serves this static build (ui.md U1); every route behind sign-in falls back to the shell.
    sveltekit({
      adapter: adapter({ fallback: "shell.html" }),
    }),
    svelteTesting(),
  ],
  test: {
    environment: "jsdom",
    setupFiles: ["src/coldlight/testing/browser.ts"],
    include: ["src/**/*.test.ts", "scripts/**/*.test.ts"],
  },
});
