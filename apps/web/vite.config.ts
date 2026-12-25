import { fileURLToPath } from "node:url";
import adapter from "@sveltejs/adapter-static";
import { sveltekit } from "@sveltejs/kit/vite";
import { svelteTesting } from "@testing-library/svelte/vite";
import { playwright } from "@vitest/browser-playwright";
import type { Plugin } from "vite";
import { defineConfig } from "vitest/config";
import { CSS_TARGETS } from "./scripts/css-targets.ts";
import { modes, storyFont, storyLocale, viewports, type Mode, type ViewportName } from "./src/coldlight/testing/story-matrix.ts";

// The whole product on this machine (deploy/scripts/dev.sh): with DEVAGOTCHI_DEV_HUB set to a local hub,
// `vite dev` shows the app's pages with live reload and passes everything the hub serves itself
// (its API, sign-in, its own pages, MCP, the machines' link) through to that hub. The hub's
// public_url is this dev server, so its redirects and links come back here.
const hub = process.env.DEVAGOTCHI_DEV_HUB;
// Every first path segment the hub's router serves (apps/hub/src), and "/" (the landing page).
const HUB_PATHS =
  "^/(api|app|admin|orgs|assets|auth|oauth|machines|operator|go|approvals|push|account|passkey|join|v2|user|oidc|" +
  "login|healthz|add|\\.well-known|token|terms|sw\\.js|support|sitemap\\.xml|signed-out|signals|robots\\.txt|" +
  "privacy|owner|offers|mcp|manifest\\.webmanifest|llms\\.txt|llms-full\\.txt|link|invite|ingest|docs|dist|device|" +
  "claim|billing|authorize|add\\.ps1|blog|guides|videos|changelog|help|tags|feed\\.xml)(/|\\?|$)|^/$";
// Pages under those segments that are this app's own when opened (the hub posts their forms).
const APP_PAGES = /^\/(machines\/add|account\/move-guest|oauth\/authorize)(\?|$)/;
// The product's hosts in development (deploy/scripts/dev.sh): the site's domain, the app on `app.` under it.
const site = process.env.DEVAGOTCHI_DEV_SITE;
// Where this server listens: the port deploy/scripts/dev.sh chose, on 127.0.0.1, where a browser sends
// *.localhost. Strict: a port another program holds is refused, never shared, so a page cannot
// come from that program instead.
const port = Number(process.env.DEVAGOTCHI_DEV_PORT ?? 5173);

// The hub sends a page to the host that answers it (apps/hub/src/ui/web/hosts.rs), but this server
// answers the app's own pages itself, on any host: a page opened on another of the product's hosts
// (after signing in on auth., say) goes to the app's host here too, as the hub sends it there.
function appPagesOnTheAppsHost(): Plugin {
  return {
    name: "devagotchi-app-pages-on-the-apps-host",
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        const host = (req.headers.host ?? "").toLowerCase();
        const name = host.replace(/:\d+$/, "");
        const page = req.method === "GET" && (req.headers.accept ?? "").includes("text/html");
        const own = name === `app.${site}` || !(name === site || name.endsWith(`.${site}`));
        // The hub's paths go on through the proxy (which serves APP_PAGES here on their own hosts).
        const hubs = new RegExp(HUB_PATHS).test(req.url ?? "");
        if (!site || !page || own || hubs) {
          next();
          return;
        }
        const port = host.match(/:(\d+)$/)?.[1];
        res.statusCode = 308;
        res.setHeader("Location", `http://app.${site}${port ? `:${port}` : ""}${req.url ?? "/"}`);
        res.end();
      });
    },
  };
}

/** SvelteKit's route announcer (its own root.svelte), which tells a screen reader each new page's
 *  title, carries an inline style, and the hub's pages refuse every inline style (`style-src
 *  'self'`, apps/hub/src/ui/web/ui_build/http.rs): the browser drops it and the announcer shows. Its
 *  rules are in the stylesheet instead (coldlight/base.css, `#svelte-announcer`), so the attribute
 *  is taken out before Svelte compiles the component. A SvelteKit whose announcer changed stops
 *  the build here, so its rules are looked at again. */
const ANNOUNCER_STYLE =
  ' style="position: absolute; left: 0; top: 0; clip: rect(0 0 0 0); clip-path: inset(50%); overflow: hidden; white-space: nowrap; width: 1px; height: 1px"';
function announcerStyleInTheStylesheet(): Plugin {
  return {
    name: "devagotchi-announcer-style-in-the-stylesheet",
    enforce: "pre",
    transform(code, id) {
      if (!id.replaceAll("\\", "/").endsWith("/@sveltejs/kit/src/runtime/components/root.svelte")) return;
      const flat = code.replace(/\r?\n\s*style="/, ' style="');
      if (!flat.includes(ANNOUNCER_STYLE)) {
        this.error("SvelteKit's root.svelte no longer carries the announcer style coldlight/base.css repeats: compare them, then update ANNOUNCER_STYLE");
      }
      return { code: flat.replace(ANNOUNCER_STYLE, ""), map: null };
    },
  };
}

export default defineConfig({
  server: hub
    ? {
        host: "127.0.0.1",
        port,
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
  // The CSS is built for the browsers that draw light-dark() themselves (scripts/css-targets.ts says why).
  // No font is inlined as a data: URL, however small: the hub's pages load fonts from the hub only
  // (`font-src 'self'`), so each font is a file of the build, kept as long as the rest.
  build: { cssTarget: CSS_TARGETS, assetsInlineLimit: (file) => (/\.(woff2?|ttf|otf)$/i.test(file) ? false : undefined) },
  plugins: [
    announcerStyleInTheStylesheet(),
    ...(hub && site ? [appPagesOnTheAppsHost()] : []),
    // The hub serves this static build (ui.md U1); every route behind sign-in falls back to the shell.
    sveltekit({
      adapter: adapter({ fallback: "shell.html" }),
      // The hub serves this build's worker at /sw.js and the app registers it there
      // (routes/worker.svelte.ts): one worker for the hub's pages and the app's.
      serviceWorker: { register: false },
    }),
  ],
  test: {
    projects: [
      // `npm test`: the unit tests, in jsdom, with Testing Library's browser build and its cleanup
      // after each test.
      {
        extends: true,
        plugins: [svelteTesting()],
        test: {
          name: "unit",
          environment: "jsdom",
          setupFiles: ["src/coldlight/testing/browser.ts"],
          include: ["src/**/*.test.ts", "scripts/**/*.test.ts"],
        },
      },
      // `npm run test-stories` (ADR 0018): every story, at each width in each mode, in Chromium.
      ...(process.env.VITEST ? (Object.keys(viewports) as ViewportName[]).flatMap((width) => modes.map((mode) => stories(width, mode))) : []),
    ],
  },
});

/** The story run at one width in one mode (stories-phone-light, …), in the story type set, language
 *  and time zone (story-matrix.ts): Storybook's Vitest addon makes each story a test that renders it,
 *  runs its play function and then axe (`a11y.test: "error"` fails it) and the layout check
 *  (.storybook/preview.ts). Built only when Vitest runs, so `vite dev` and `vite build` never load
 *  Storybook. */
function stories(width: ViewportName, mode: Mode) {
  return {
    extends: true as const,
    plugins: [
      import("@storybook/addon-vitest/vitest-plugin").then(({ storybookTest }) =>
        storybookTest({
          configDir: fileURLToPath(new URL("./.storybook", import.meta.url)),
          initialGlobals: { viewport: { value: width, isRotated: false }, theme: mode, font: storyFont },
        }),
      ),
    ],
    test: {
      name: `stories-${width}-${mode}`,
      browser: {
        enabled: true,
        headless: true,
        // One language and time zone, so a story's dates and numbers read alike on every computer.
        provider: playwright({ contextOptions: storyLocale }),
        instances: [{ browser: "chromium" as const }],
      },
    },
  };
}
