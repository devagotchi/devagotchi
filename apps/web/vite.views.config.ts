// The views a person sees outside the app: today the deploy view (src/views/deploy), built after
// the app (`npm run build`) into one self-contained file, build/views/deploy.html, which the
// binary carries (services/deployment/deploy/build.rs, DEVAGOTCHI_UI_EMBED) and serves two ways: as an MCP Apps
// resource in a chat, whose frame may fetch nothing, and as a page on 127.0.0.1. So everything is
// inlined (the script, the styles, any small image), and the type sets' font files are left out:
// the view draws in the page's default set, `system`, each computer's own font, as the app does
// until a person picks another.

import { svelte } from "@sveltejs/vite-plugin-svelte";
import { defineConfig, type Plugin } from "vite";
import { CSS_TARGETS } from "./scripts/css-targets.ts";

/** The tokens' font faces and Fontsource imports, taken out of the view's CSS. */
function noFontFiles(): Plugin {
  return {
    name: "devagotchi-views-no-font-files",
    enforce: "pre",
    transform(code, id) {
      if (!id.replace(/\\/g, "/").endsWith("/tokens/build/tokens.css")) return null;
      const out = code.replace(/^@import "@fontsource-variable\/[^"]+";\n/gm, "").replace(/@font-face\s*\{[^}]*\}\n?/g, "");
      return { code: out, map: null };
    },
  };
}

/** The page with its script and styles written into it, and nothing else left in the output. */
function oneFile(name: string): Plugin {
  return {
    name: "devagotchi-views-one-file",
    enforce: "post",
    generateBundle(_options, bundle) {
      const page = Object.values(bundle).find((item) => item.type === "asset" && item.fileName.endsWith(".html"));
      if (!page || page.type !== "asset") throw new Error("the view's page is not in the bundle");
      let html = String(page.source);
      for (const [file, item] of Object.entries(bundle)) {
        if (item === page) continue;
        if (item.type === "chunk") {
          const tag = new RegExp(`<script[^>]*src="[^"]*${escape(item.fileName)}"[^>]*></script>`);
          if (!tag.test(html)) throw new Error(`${item.fileName} is not the page's script`);
          // A closing script tag inside the code would end the element early.
          const code = item.code.replace(/<\/script/gi, "<\\/script");
          html = html.replace(tag, () => `<script type="module">${code}</script>`);
        } else if (item.fileName.endsWith(".css")) {
          const tag = new RegExp(`<link[^>]*href="[^"]*${escape(item.fileName)}"[^>]*>`);
          if (!tag.test(html)) throw new Error(`${item.fileName} is not the page's styles`);
          html = html.replace(tag, () => `<style>${String(item.source)}</style>`);
        } else {
          throw new Error(`${item.fileName} would be a second file; the view is one`);
        }
        delete bundle[file];
      }
      delete bundle[page.fileName];
      this.emitFile({ type: "asset", fileName: name, source: html });
    },
  };
}

function escape(text: string): string {
  return text.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
}

export default defineConfig({
  root: "src/views/deploy",
  base: "./",
  plugins: [noFontFiles(), svelte(), oneFile("deploy.html")],
  build: {
    outDir: "../../../build/views",
    emptyOutDir: false,
    cssTarget: CSS_TARGETS,
    cssCodeSplit: false,
    modulePreload: false,
    assetsInlineLimit: () => true,
    rolldownOptions: { output: { codeSplitting: false } },
  },
});
