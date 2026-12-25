// Every page's declaration held to what the engine checks (ADR 0027 point 2,
// `cloud_pages_hold_what_they_read`). A page's meta.ts names what it needs (`access`, a permission;
// `flag`, a flag); the engine's access matrix says who may call each endpoint, generated into the
// client as its `needs`, and each endpoint says the flag it is behind. For each page folder, the
// endpoints its files import from the generated client are its reads (a GET) and its changes:
//
// - the permission it declares is one an endpoint it reads checks (a page never declares a
//   permission its endpoints do not check);
// - every endpoint it must read needs no more than that: anyone, any account, or the declared
//   permission. A read it shows only when the engine lets this viewer have it (`permitted(…)`,
//   Overview's tiles) is the engine's to answer;
// - an endpoint behind a flag is either behind the flag the page declares (off, the page is not
//   shown) or read by a page that asks the one answer for that flag by its key;
// - no page decides on its own: no folder glob, no permission read outside the one answer's rules.

import { describe, expect, it } from "vitest";
import type { Endpoint } from "../api/call.ts";
import type { Requires } from "./access.svelte.ts";
import type { DomainMeta } from "./(space)/domain.ts";
import { domainsOf } from "./(space)/shell.ts";
import { sections } from "./(ops)/sections.ts";

type AnyEndpoint = Endpoint<unknown, unknown>;

const isEndpoint = (value: unknown): value is AnyEndpoint =>
  typeof value === "object" && value !== null && "name" in value && "method" in value && "path" in value && "ai" in value;

/** Every generated endpoint constant, by the name a page imports it by. */
const endpoints = new Map<string, AnyEndpoint>();
for (const module of Object.values(import.meta.glob<Record<string, unknown>>("../api/generated/*.ts", { eager: true }))) {
  for (const [name, value] of Object.entries(module)) if (isEndpoint(value)) endpoints.set(name, value);
}

/** Every route file's text, by its path from here: the code a page runs, not its tests or stories. */
const sources = Object.fromEntries(
  Object.entries(import.meta.glob<string>("./**/*.{svelte,ts}", { query: "?raw", import: "default", eager: true })).filter(
    ([path]) => !/\.(test|stories)\.|fixtures\.ts$|content\.ts$|meta\.ts$/.test(path),
  ),
);

/** The page a folder's files make: everything under `folder`. */
const filesOf = (folder: string) => Object.entries(sources).filter(([path]) => path.startsWith(folder));

/** The generated endpoints `text` imports. */
function importsOf(text: string): AnyEndpoint[] {
  const found: AnyEndpoint[] = [];
  for (const match of text.matchAll(/import\s*\{([^}]*)\}\s*from\s*"[^"]*api\/generated\/[^"]+"/g)) {
    for (const part of (match[1] ?? "").split(",")) {
      const name = part.trim();
      if (name === "" || name.startsWith("type ")) continue;
      const endpoint = endpoints.get(name.split(/\s+as\s+/)[0] ?? name);
      if (endpoint) found.push(endpoint);
    }
  }
  return found;
}

/** The endpoint constants `text` reads only through `permitted(…)`: shown when the engine allows. */
const permittedIn = (text: string) => new Set([...text.matchAll(/permitted\(\s*call\(\s*(\w+)/g)].map((match) => match[1]));

interface Page {
  name: string;
  folder: string;
  requires: Requires;
}

/** A page folder and what its meta.ts declares, for every page the app and Cloud Admin build. */
function pages(): Page[] {
  const cloud = sections.flatMap((section) =>
    section.pages
      .filter((page) => !page.external)
      .map((page) => {
        const own = `./(ops)/cloud/${section.folder}/${page.folder}/`;
        // A section whose pages are one folder drawn per tab (Content's `[tab]`).
        const folder = filesOf(own).length > 0 ? own : `./(ops)/cloud/${section.folder}/[tab]/`;
        return { name: page.href, folder, requires: page.requires };
      }),
  );
  // The app's domains as its layout reads them (`./<folder>/meta.ts` from inside `(space)`): a
  // glob's parentheses are a pattern's own, so the folders are found by every meta.ts here.
  const metas = Object.fromEntries(
    Object.entries(import.meta.glob<{ meta: DomainMeta }>("./**/meta.ts", { eager: true }))
      .filter(([path]) => /^\.\/\(space\)\/[^/]+\/meta\.ts$/.test(path))
      .map(([path, module]) => [path.replace("./(space)/", "./"), module]),
  );
  const domains = domainsOf(metas).map((domain) => ({
    name: domain.href,
    folder: `./(space)/${domain.folder}/`,
    requires: domain.requires,
  }));
  // The pages outside both shells declare nothing: they read what anyone or any account may.
  const others = ["./(access)/account/", "./(access)/claim/", "./(access)/connect/", "./(access)/signup/", "./(access)/reset/", "./(access)/join/", "./(access)/oauth/"].map((folder) => ({
    name: folder,
    folder,
    requires: {},
  }));
  return [...cloud, ...domains, ...others];
}

describe("every page's declaration", () => {
  const all = pages();

  it("finds every page and what it reads, every endpoint with its decision", () => {
    for (const endpoint of endpoints.values()) expect(endpoint.needs, endpoint.name).toBeDefined();
    expect(all.filter((page) => page.folder.startsWith("./(space)/")).length).toBeGreaterThanOrEqual(10);
    expect(all.filter((page) => page.folder.startsWith("./(ops)/")).length).toBeGreaterThanOrEqual(15);
    for (const page of all) {
      expect(filesOf(page.folder).length, `${page.name}: no files in ${page.folder}`).toBeGreaterThan(0);
    }
  });

  for (const page of all) {
    it(`${page.name} holds what its endpoints check`, () => {
      const files = filesOf(page.folder);
      const text = files.map(([, source]) => source).join("\n");
      const used = [...new Map(files.flatMap(([, source]) => importsOf(source)).map((endpoint) => [endpoint.name, endpoint])).values()];
      const optional = permittedIn(text);
      const named = (endpoint: AnyEndpoint) => [...endpoints.entries()].find(([, each]) => each === endpoint)?.[0] ?? endpoint.name;
      const reads = used.filter((endpoint) => endpoint.method === "GET");
      const required = reads.filter((endpoint) => !optional.has(named(endpoint)));

      if (page.requires.access) {
        expect(
          reads.map((endpoint) => endpoint.needs),
          `${page.name} declares ${page.requires.access}, which none of the endpoints it reads checks`,
        ).toContain(page.requires.access);
      }
      for (const endpoint of required) {
        expect(
          ["anyone", "account", page.requires.access],
          `${page.name} reads ${endpoint.name}, which needs ${endpoint.needs}: declare it, or read it through permitted()`,
        ).toContain(endpoint.needs);
      }
      for (const endpoint of used.filter((each) => each.flag !== undefined)) {
        const declared = page.requires.flag === endpoint.flag;
        const asked = text.includes(`"${endpoint.flag}"`);
        expect(declared || asked, `${page.name} uses ${endpoint.name}, behind ${endpoint.flag}: declare the flag in its meta.ts, or ask the one answer for it`).toBe(true);
      }
    });
  }
});

describe("no page decides on its own", () => {
  it("only the shells and their section lists glob the meta.ts folders", () => {
    const globbing = Object.entries(sources)
      .filter(([, source]) => /import\.meta\.glob\s*[<(]/.test(source))
      .map(([path]) => path)
      .sort();
    expect(globbing).toEqual(["./(ops)/sections.ts", "./(space)/+layout.svelte"]);
  });

  it("reads permissions and flags through the one answer's rules alone", () => {
    const deciding = Object.entries(sources)
      .filter(([path]) => path !== "./access.svelte.ts")
      .filter(([, source]) => /(?:session|answer)\??\.(?:permissions\.includes\(|flags\[)/.test(source))
      .map(([path]) => path);
    expect(deciding).toEqual([]);
  });
});
