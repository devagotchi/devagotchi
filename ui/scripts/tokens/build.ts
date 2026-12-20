// The token build (ui.md U4): it generates the palette (palette.ts, from
// primitive/palette.seeds.json: each colour's 12 steps, ui.md U20), Style Dictionary resolves it with
// the DTCG sources in src/coldlight/tokens/, and this script writes, into tokens/build/:
//   palette.tokens.json the generated palette, which only the semantic layer reads;
//   tokens.css  every semantic and composite token as a `--cl-*` custom property on :root, a
//               colour as `light-dark(<light>, <dark>)` so `data-mode` on any element sets the
//               mode inside it (emit.ts, ui.md U20), and every duration 0ms under
//               prefers-reduced-motion;
//   tokens.ts   a map from each token's name to its `var(--cl-*)`, for TypeScript;
//   variants.ts each component's variants (tokens/component/, variants.ts), whose blocks tokens.css
//               carries: a variant is data, and each pair its contrast declares is checked (D8);
//   fonts.ts    every type set (semantic/font.<name>.tokens.json): its name, label and what it is
//               for, for a picker and for Storybook's Font switch;
//   tokens.json each token's name, CSS property, layer, type, description and values, which the
//               catalog (scripts/catalog/build.ts) publishes for people and AIs.
// Primitive tokens are resolved but never emitted, so a component cannot reach a raw value.
// The build fails, saying how to fix it, on two names that collide, on a text colour that
// does not reach WCAG AA contrast on the background it is meant for, in either theme, and on a
// ground (the canvas or a surface) that is pure white or pure black (ui.md U17).

import { existsSync } from "node:fs";
import { mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { relative, resolve as resolvePath } from "node:path";
import StyleDictionary from "style-dictionary";
import { contrast } from "./contrast.ts";
import { css, modeProblems, ts, typeSets, type Face, type TypeSet } from "./emit.ts";
import { paletteTokens, type Seeds } from "./palette.ts";
import { specGaps, specOf, variantBlocks, variantProblems, variantsOf, variantsTs, type VariantSpec } from "./variants.ts";

const SOURCES = "src/coldlight/tokens";
const OUT = `${SOURCES}/build`;
const PREFIX = "cl";

/** Text colours and the backgrounds each is meant for; each pair must reach 4.5:1. */
export const READABLE_PAIRS: ReadonlyArray<readonly [string, string]> = [
  ["color.fg.default", "color.bg.page"],
  ["color.fg.default", "color.bg.surface"],
  ["color.fg.default", "color.bg.soft"],
  ["color.fg.default", "color.accent.subtle"],
  ["color.fg.default", "color.success.subtle"],
  ["color.fg.default", "color.warning.subtle"],
  ["color.fg.default", "color.pending.subtle"],
  ["color.fg.default", "color.danger.subtle"],
  ["color.fg.muted", "color.bg.page"],
  ["color.fg.muted", "color.bg.surface"],
  ["color.bg.surface", "color.fg.muted"],
  ["color.accent.fg", "color.bg.page"],
  ["color.accent.fg", "color.bg.surface"],
  ["color.accent.fg", "color.bg.soft"],
  ["color.accent.fg", "color.accent.subtle"],
  ["color.accent.on-fill", "color.accent.fill"],
  ["color.accent.on-fill", "color.accent.fill-lit"],
  ["color.action.on-fill", "color.action.fill"],
  ["color.action.on-fill", "color.action.fill-lit"],
  ["color.success.fg", "color.bg.surface"],
  ["color.success.fg", "color.success.subtle"],
  ["color.warning.fg", "color.bg.surface"],
  ["color.warning.fg", "color.warning.subtle"],
  ["color.pending.fg", "color.bg.surface"],
  ["color.pending.fg", "color.pending.subtle"],
  ["color.danger.fg", "color.bg.surface"],
  ["color.danger.fg", "color.danger.subtle"],
  ["color.danger.on-fill", "color.danger.fill"],
  ["color.danger.on-fill", "color.danger.fill-lit"],
  ["color.brand.on-fill", "color.brand.start"],
  ["color.brand.on-fill", "color.brand.end"],
  ["color.diff.added-fg", "color.diff.added-bg"],
  ["color.diff.removed-fg", "color.diff.removed-bg"],
  // A control answering a hand: its lit label on its fill, at rest and under the pointer, and an
  // edged or quiet control's lit label on the soft hover fill.
  ["color.action.on-fill-lit", "color.action.fill"],
  ["color.action.on-fill-lit", "color.action.fill-lit"],
  ["color.action.on-fill-lit", "color.fg.default"],
  ["color.danger.on-fill-lit", "color.danger.fill"],
  ["color.danger.on-fill-lit", "color.danger.fill-lit"],
  ["color.accent.fg-lit", "color.bg.soft"],
  ["color.accent.fg-lit", "color.accent.subtle"],
  ["color.danger.fg-lit", "color.bg.soft"],
];

/** The grounds everything stands on; none may be pure white or pure black (ui.md U17). */
export const GROUNDS: ReadonlyArray<string> = ["color.bg.page", "color.bg.surface", "color.bg.soft"];

type Mode = "light" | "dark";

export interface BuiltToken {
  name: string;
  css: string;
  layer: "semantic" | "composite" | "component";
  type: string;
  description: string;
  value: string;
  dark?: string;
}

/** `--cl-` and the token's path joined by `-`; a step's `-1` keeps its minus (`--cl-step--1`). */
StyleDictionary.registerTransform({
  name: "cl/name",
  type: "name",
  transform: (token) => [PREFIX, ...token.path].join("-"),
});

const TRANSFORMS = [
  "cl/name",
  "color/css",
  "fontFamily/css",
  "cubicBezier/css",
  "shadow/css/shorthand",
  "typography/css/shorthand",
];

/** The type set every page has unless a scope says otherwise (data-font, ui.md U20). */
export const DEFAULT_FONT = "system";

async function resolve(mode: Mode, font = DEFAULT_FONT): Promise<BuiltToken[]> {
  const sd = new StyleDictionary({
    source: [
      `${OUT}/palette.tokens.json`,
      `${SOURCES}/primitive/**/*.tokens.json`,
      `${SOURCES}/semantic/size.tokens.json`,
      `${SOURCES}/semantic/color.${mode}.tokens.json`,
      `${SOURCES}/semantic/font.${font}.tokens.json`,
      `${SOURCES}/composite/**/*.tokens.json`,
      `${SOURCES}/component/**/*.tokens.json`,
    ],
    usesDtcg: true,
    log: { verbosity: "silent", warnings: "error", errors: { brokenReferences: "throw" } },
    platforms: { css: { transforms: TRANSFORMS } },
  });
  const { allTokens } = await sd.getPlatformTokens("css");
  return allTokens
    .map((token) => ({ token, layer: token.filePath.replaceAll("\\", "/").split("/").at(-2) }))
    .filter(({ layer }) => layer === "semantic" || layer === "composite" || layer === "component")
    .map(({ token, layer }) => ({
      name: token.path.join("."),
      css: `--${token.name}`,
      layer: layer as BuiltToken["layer"],
      type: String(token.$type),
      description: String(token.$description ?? ""),
      value: String(token.$value),
    }));
}

function fail(lines: string[]): never {
  console.error(["tokens: the build refused these tokens.", ...lines.map((l) => `  - ${l}`)].join("\n"));
  process.exit(1);
}

function checkNames(tokens: BuiltToken[]): void {
  const seen = new Map<string, string>();
  const clashes: string[] = [];
  for (const token of tokens) {
    const other = seen.get(token.css);
    if (other) {
      clashes.push(
        `${other} and ${token.name} both become ${token.css}. Rename one key in its .tokens.json so the CSS names differ.`,
      );
    }
    seen.set(token.css, token.name);
  }
  if (clashes.length) fail(clashes);
}

function checkContrast(byMode: Record<Mode, Map<string, BuiltToken>>): void {
  const problems: string[] = [];
  for (const mode of ["light", "dark"] as const) {
    for (const [fg, bg] of READABLE_PAIRS) {
      const a = byMode[mode].get(fg);
      const b = byMode[mode].get(bg);
      if (!a || !b) {
        problems.push(`${mode}: ${!a ? fg : bg} is listed in READABLE_PAIRS but is not a token. Add it, or take the pair out.`);
        continue;
      }
      const ratio = contrast(a.value, b.value);
      if (ratio < 4.5) {
        problems.push(
          `${mode}: ${fg} (${a.value}) on ${bg} (${b.value}) is ${ratio.toFixed(2)}:1; text needs 4.5:1 (WCAG AA). ` +
            `Point ${fg} or ${bg} at a darker or lighter step of its scale (primitive/palette.seeds.json).`,
        );
      }
    }
  }
  if (problems.length) fail(problems);
}

function checkGrounds(byMode: Record<Mode, Map<string, BuiltToken>>): void {
  const problems: string[] = [];
  for (const mode of ["light", "dark"] as const) {
    for (const name of GROUNDS) {
      const token = byMode[mode].get(name);
      if (!token) {
        problems.push(`${mode}: ${name} is listed in GROUNDS but is not a token. Add it, or take it out.`);
        continue;
      }
      const value = token.value.trim().toLowerCase();
      if (["#fff", "#ffffff", "#000", "#000000", "white", "black"].includes(value)) {
        problems.push(
          `${mode}: ${name} is ${token.value}; no ground is pure white or pure black (ui.md U17). ` +
            "Point it at a step of palette.neutral (primitive/palette.seeds.json).",
        );
      }
    }
  }
  if (problems.length) fail(problems);
}

// The palette first: Style Dictionary reads it as a source, beside the primitive files.
await mkdir(OUT, { recursive: true });
try {
  const seeds = JSON.parse(await readFile(`${SOURCES}/primitive/palette.seeds.json`, "utf8")) as Seeds;
  await writeFile(`${OUT}/palette.tokens.json`, `${JSON.stringify(paletteTokens(seeds), null, 2)}\n`);
} catch (error) {
  fail([`primitive/palette.seeds.json: ${(error as Error).message}`]);
}
const [light, dark] = await Promise.all([resolve("light"), resolve("dark")]);
// Every type set beside the default one, from its semantic/font.<name>.tokens.json: each writes the
// tokens its fonts change (the font roles, and every type shorthand that names one) whole.
const fontNames = (await readdir(`${SOURCES}/semantic`))
  .map((file) => /^font\.(.+)\.tokens\.json$/.exec(file)?.[1])
  .filter((name): name is string => name !== undefined)
  .sort((a, b) => (a === DEFAULT_FONT ? -1 : b === DEFAULT_FONT ? 1 : a.localeCompare(b)));
if (!fontNames.includes(DEFAULT_FONT)) {
  fail([`semantic/font.${DEFAULT_FONT}.tokens.json is missing: the default type set has to exist.`]);
}
const lightByName = new Map(light.map((t) => [t.name, t]));
const fontSets = await Promise.all(fontNames.map(async (name) => [name, await resolve("light", name)] as const));
const changedByFont = new Set<string>();
for (const [, set] of fontSets) {
  for (const t of set) if (lightByName.get(t.name)?.value !== t.value) changedByFont.add(t.name);
}
const fonts = Object.fromEntries(
  fontSets.map(([name, set]) => [name, set.filter((t) => changedByFont.has(t.name))]),
);
// What each type set says about itself and the fonts it brings, in its file's
// `$extensions["devagotchi.typeset"]`: a font from a package (its CSS, with every alphabet's file and
// the licence the package ships) or a file in the repository, with the licence beside it.
interface Declared {
  label?: string;
  about?: string;
  faces?: Array<{ package: string; css: string[] } | (Omit<Face, "file"> & { file: string; licence: string })>;
}
const root = resolvePath("..");
const sets: TypeSet[] = [];
const imports = new Set<string>();
const faceByFile = new Map<string, Face>();
const typeProblems: string[] = [];
for (const name of fontNames) {
  const file = `${SOURCES}/semantic/font.${name}.tokens.json`;
  const declared = (JSON.parse(await readFile(file, "utf8")) as { $extensions?: Record<string, Declared> }).$extensions?.[
    "devagotchi.typeset"
  ];
  if (!declared?.label || !declared.about) {
    typeProblems.push(`${file} needs $extensions["devagotchi.typeset"] with a label and an about: what a person sees when they choose it.`);
    continue;
  }
  sets.push({ name, label: declared.label, about: declared.about });
  for (const face of declared.faces ?? []) {
    if ("package" in face) {
      const dir = resolvePath("node_modules", face.package);
      if (!existsSync(resolvePath(dir, "LICENSE"))) {
        typeProblems.push(`${name}: ${face.package} is not installed, or ships no LICENSE: npm install --save-dev ${face.package}.`);
      }
      for (const sheet of face.css) {
        if (!existsSync(resolvePath(dir, sheet))) typeProblems.push(`${name}: ${face.package} has no ${sheet}.`);
        imports.add(`${face.package}/${sheet}`);
      }
    } else {
      if (!existsSync(resolvePath(root, face.file))) typeProblems.push(`${name}: ${face.file} does not exist.`);
      if (!existsSync(resolvePath(root, face.licence))) {
        typeProblems.push(`${name}: ${face.file} needs its licence beside it; ${face.licence} does not exist.`);
      }
      // A face's file is named from the repository's root; the CSS names it from where tokens.css is.
      const from = relative(resolvePath(OUT), resolvePath(root, face.file)).replaceAll("\\", "/");
      faceByFile.set(face.file, { family: face.family, file: from, style: face.style, weight: face.weight });
    }
  }
}
if (typeProblems.length) fail(typeProblems);
const faces = [...faceByFile.values()];
const byMode = {
  light: new Map(light.map((t) => [t.name, t])),
  dark: new Map(dark.map((t) => [t.name, t])),
};
const tokens = light.map((t) => {
  const other = byMode.dark.get(t.name);
  return other && other.value !== t.value ? { ...t, dark: other.value } : t;
});
checkNames(tokens);
const modes = modeProblems(tokens);
if (modes.length) fail(modes);
checkContrast(byMode);
checkGrounds(byMode);
// Component variants (tokens/component/): each file's spec, its variants, their blocks and checks.
const specs: VariantSpec[] = [];
for (const file of (await readdir(`${SOURCES}/component`)).filter((f) => f.endsWith(".tokens.json")).sort()) {
  const spec = specOf(JSON.parse(await readFile(`${SOURCES}/component/${file}`, "utf8")) as Record<string, unknown>);
  if (!spec) fail([`component/${file} needs $extensions["devagotchi.variants"]: its attribute, axes, states, layers and contrast.`]);
  const gaps = specGaps(spec);
  if (gaps.length) fail(gaps.map((gap) => `component/${file}: ${gap}`));
  specs.push(spec);
}
const variantFailures = specs.flatMap((spec) => variantProblems(spec, byMode, [...GROUNDS].slice(0, 2)));
if (variantFailures.length) fail(variantFailures);
const variantLists = Object.fromEntries(specs.map((spec) => [spec.component, variantsOf(spec, tokens)]));
const blocks = specs.flatMap((spec) => variantBlocks(spec, tokens));

await mkdir(OUT, { recursive: true });
await Promise.all([
  writeFile(`${OUT}/tokens.css`, css(tokens, { fonts, faces, imports: [...imports], variants: blocks })),
  writeFile(`${OUT}/variants.ts`, variantsTs(variantLists)),
  writeFile(`${OUT}/fonts.ts`, typeSets(sets)),
  writeFile(`${OUT}/tokens.ts`, ts(tokens)),
  writeFile(`${OUT}/tokens.json`, `${JSON.stringify(tokens, null, 2)}\n`),
]);
console.log(`tokens: ${tokens.length} tokens (${tokens.filter((t) => t.dark).length} with a dark value) in ${OUT}`);
