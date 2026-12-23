// ColdLight is a library that is lifted out of this repository as a package later (POA&M 103,
// src/coldlight/README.md): nothing under src/coldlight/ may reach outside it, and nothing in it may
// name the product. A product tie that is truly needed lives in a product layer outside coldlight/
// (ADR 0013). This reads every source file and fails on either, naming the file and the line.

import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";

const COLDLIGHT = resolve(dirname(fileURLToPath(import.meta.url)), "..");
/** What the build writes is checked through its sources. */
const GENERATED = join(COLDLIGHT, "tokens", "build");
/** The product's name, in any case. A white-label library names no product. */
const PRODUCT = /devagotchi/i;
/** Bare specifiers that belong to the app, not to a package: SvelteKit's, and the app's aliases. */
const APP_ONLY = /^(\$app|\$env|\$lib|\$service-worker)(\/|$)|^#(?!coldlight\/)/;

function sources(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return path === GENERATED ? [] : sources(path);
    return /\.(ts|svelte|json|css|md)$/.test(entry.name) ? [path] : [];
  });
}

/** Every module a file imports, with its line. */
function imports(text: string): Array<{ spec: string; line: number }> {
  const found: Array<{ spec: string; line: number }> = [];
  const pattern = /(?:\bfrom\s*|\bimport\s*\(\s*|\bimport\s+)["']([^"']+)["']/g;
  for (const match of text.matchAll(pattern)) {
    found.push({ spec: match[1] as string, line: text.slice(0, match.index).split("\n").length });
  }
  return found;
}

describe("ColdLight stands alone", () => {
  const files = sources(COLDLIGHT);

  it("finds its sources", () => {
    expect(files.length).toBeGreaterThan(100);
  });

  it("imports nothing from outside src/coldlight/", () => {
    const outside: string[] = [];
    for (const file of files.filter((f) => /\.(ts|svelte)$/.test(f))) {
      for (const { spec, line } of imports(readFileSync(file, "utf8"))) {
        const where = `${relative(COLDLIGHT, file)}:${line} imports ${spec}`;
        if (spec.startsWith(".")) {
          const target = resolve(dirname(file), spec.replace(/\?.*$/, ""));
          if (relative(COLDLIGHT, target).startsWith("..")) outside.push(where);
        } else if (APP_ONLY.test(spec)) {
          outside.push(where);
        }
      }
    }
    expect(outside, "ColdLight reaches outside itself: move the piece into coldlight/, or the tie into the product's own layer").toEqual([]);
  });

  it("names no product", () => {
    const named: string[] = [];
    // This file names the product only to look for it.
    for (const file of files.filter((f) => f !== fileURLToPath(import.meta.url))) {
      readFileSync(file, "utf8")
        .split("\n")
        .forEach((text, i) => {
          if (PRODUCT.test(text)) named.push(`${relative(COLDLIGHT, file)}:${i + 1}: ${text.trim().slice(0, 100)}`);
        });
    }
    expect(named, "ColdLight is white-label: a product's name belongs to the product, not to the library").toEqual([]);
  });
});
