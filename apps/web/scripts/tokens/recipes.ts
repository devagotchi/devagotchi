// The recipe tier and the composites that read roles by reference (ADRs 0013 to 0015): depth (its
// five parts and six steps), bevels, glows, glass, motion (springs, ambient loops), the presets of
// each visual family, the surface recipes, the backdrops and the effects tiers. Style Dictionary
// builds the colour roles and the older composites (build.ts); this module reads the rest itself,
// because these values must keep their references: a shadow written once reads `var(--cl-color-
// depth-key)`, so it is light in light and dark in dark, and a family or an effects tier that
// redraws one part redraws every step made of it, in its scope only.
//
// How the CSS works (emit.ts writes it, in this order):
//   :root                                    every token of these files that names no other token;
//   :root, [data-family], [data-fx], [data-seeds]
//                                            every token that names others, as `var()`, so each scope
//                                            root works it out again from what is true there;
//   [data-family="<name>"]                   what a family changes (and flat's values for all of them,
//                                            so a flat section inside a glass one is flat again);
//   [data-fx="full"], then [data-fx="lite"] (and lite inside any scope root, so the person's light
//                                            tier always wins over a section asking for full);
//   @media / @supports                       the person's settings, last, so they win over every
//                                            family and tier: reduced transparency, more contrast,
//                                            forced colours, no backdrop-filter, reduced motion.
// Then, in `@layer recipes`, the rules that paint a scope: `[data-surface]`, `[data-depth]` and
// `[data-backdrop]`, each reading only the tokens above; and the ambient keyframes.
//
// The build refuses, saying how to fix it: a reference to nothing; a family or a tier that sets a
// token no file defines; and any text (ink, muted, accent) on a preset or surface under 4.5:1 in
// any family and mode, measured over the page and over every stop of every backdrop when its fill
// is translucent (WCAG 2.2 1.4.3, measured, not assumed).

import { readFileSync, readdirSync } from "node:fs";
import { contrast, over, parse } from "./contrast.ts";
import { block } from "./emit.ts";
import { linear, type SpringSpec } from "./springs.ts";

export type Mode = "light" | "dark";
export const BOTH: readonly Mode[] = ["light", "dark"];

/** A token as its file writes it, before anything it names is looked up. */
export interface Raw {
  name: string;
  type: string;
  value: unknown;
  description: string;
  file: string;
}

/** What the rest of the build already knows: the tokens Style Dictionary built (by name, in each
 *  mode, with their CSS value) and the primitives (palette, scales), which are never emitted. */
export interface Context {
  built: Record<Mode, Map<string, { value: string; type: string }>>;
  /** Each of those tokens' CSS value as tokens.css declares it (`light-dark()` where the modes differ). */
  declared: Map<string, string>;
  primitives: Map<string, string>;
}

/** A layer of tokens by name; a scope is layers, the last one winning. */
export type Layer = Map<string, Raw>;

const REF = /\{([^{}]+)\}/g;

export const cssName = (name: string): string => `--cl-${name.split(".").join("-")}`;

/** Every token in a DTCG tree, its `$type` inherited from its groups. */
export function flatten(json: Record<string, unknown>, file: string): Raw[] {
  const out: Raw[] = [];
  const walk = (node: Record<string, unknown>, path: string[], inherited: string | undefined) => {
    const type = (node.$type as string | undefined) ?? inherited;
    for (const [key, child] of Object.entries(node)) {
      if (key.startsWith("$") || !child || typeof child !== "object" || Array.isArray(child)) continue;
      const node = child as Record<string, unknown>;
      if ("$value" in node) {
        out.push({
          name: [...path, key].join("."),
          type: (node.$type as string | undefined) ?? type ?? "",
          value: node.$value,
          description: String(node.$description ?? ""),
          file,
        });
      } else {
        walk(node, [...path, key], type);
      }
    }
  };
  walk(json, [], undefined);
  return out;
}

/** One shadow layer as DTCG writes it. */
interface ShadowLayer {
  color: string;
  offsetX: string;
  offsetY: string;
  blur: string;
  spread: string;
  inset?: boolean;
}

/** A value as CSS text, its references still in braces. */
export function text(value: unknown, type: string): string {
  if (typeof value === "string") return value;
  if (typeof value === "number") return String(value);
  if (type === "cubicBezier" && Array.isArray(value)) return `cubic-bezier(${value.join(", ")})`;
  if (type === "shadow" && value && typeof value === "object") {
    const layers = (Array.isArray(value) ? value : [value]) as ShadowLayer[];
    return layers
      .map((l) => [l.inset ? "inset" : "", l.offsetX, l.offsetY, l.blur, l.spread, l.color].filter((part) => part !== "").join(" "))
      .join(", ");
  }
  throw new Error(`a ${type} value of ${JSON.stringify(value)} cannot be written as CSS`);
}

function find(scope: readonly Layer[], name: string): Raw | undefined {
  for (let i = scope.length - 1; i >= 0; i--) {
    const raw = scope[i]?.get(name);
    if (raw) return raw;
  }
  return undefined;
}

/** The CSS a token is declared with: another token it names is `var()`; a primitive its value. */
export function emitValue(raw: Raw, scope: readonly Layer[], ctx: Context): string {
  return text(raw.value, raw.type).replace(REF, (_, ref: string) => {
    if (find(scope, ref) || ctx.built.light.has(ref)) return `var(${cssName(ref)})`;
    const primitive = ctx.primitives.get(ref);
    if (primitive !== undefined) return primitive;
    throw new Error(`${raw.file}: ${raw.name} names {${ref}}, which is no token. Check the name in the catalog (apps/web/CATALOG.md).`);
  });
}

/** A token's value in one mode, everything it names looked up, as the browser ends up with it. */
export function resolve(name: string, mode: Mode, scope: readonly Layer[], ctx: Context, seen: string[] = []): string {
  const raw = find(scope, name);
  if (!raw) {
    const built = ctx.built[mode].get(name);
    if (built) return built.value;
    const primitive = ctx.primitives.get(name);
    if (primitive !== undefined) return primitive;
    throw new Error(`{${name}} is no token (named by ${seen.at(-1) ?? "a check"}).`);
  }
  if (seen.includes(name)) throw new Error(`${raw.file}: ${[...seen, name].join(" → ")} names itself.`);
  return text(raw.value, raw.type).replace(REF, (_, ref: string) => resolve(ref, mode, scope, ctx, [...seen, name]));
}

const namesOthers = (raw: Raw, scope: readonly Layer[], ctx: Context): boolean =>
  [...text(raw.value, raw.type).matchAll(REF)].some(([, ref]) => Boolean(find(scope, ref as string) || ctx.built.light.has(ref as string)));

/** A family as its file describes itself. */
export interface Family {
  name: string;
  label: string;
  about: string;
  /** The family's name in the original ColdLight. */
  original: string;
  /** Whether it may only be used over a backdrop (glass: ADR 0014 point 5). */
  needsBackdrop: boolean;
  layer: Layer;
}

/** A backdrop: its name, what it is for, and the colours behind a pane over it (measured). */
export interface Backdrop {
  name: string;
  about: string;
  stops: string[];
}

/** The effects tiers and what each may draw per viewport (ADR 0015 point 2). */
export interface Tier {
  name: string;
  about: string;
  blurred: number;
  filtered: number;
  loops: number;
}

/** Where each settings scope is written. */
const WHEN: Record<string, { open: string; selector: string }> = {
  "reduced-transparency": { open: "@media (prefers-reduced-transparency: reduce)", selector: "" },
  "contrast-more": { open: "@media (prefers-contrast: more)", selector: "" },
  "forced-colors": { open: "@media (forced-colors: active)", selector: "" },
  "no-backdrop-filter": { open: "@supports not ((backdrop-filter: blur(1px)) or (-webkit-backdrop-filter: blur(1px)))", selector: "" },
  "reduced-motion": { open: "@media (prefers-reduced-motion: reduce)", selector: "" },
};

/** Every element where a scope starts, so tokens that name others are worked out there again. */
export const SCOPE_ROOTS = ":root, [data-family], [data-fx], [data-seeds]";

/** The CSS properties a recipe's axes paint. */
const PAINT: Array<[axis: string, property: string]> = [
  ["fill", "background-color"],
  ["image", "background-image"],
  ["ink", "color"],
  ["edge", "border-color"],
  ["edge-width", "border-width"],
  ["radius", "border-radius"],
  ["shadow", "box-shadow"],
  ["filter", "backdrop-filter"],
];

export interface RecipeBuild {
  /** Each token, resolved in light and dark, for the catalog, tokens.ts and tokens.json. */
  tokens: Array<{ name: string; css: string; layer: "composite" | "recipe"; type: string; description: string; value: string; dark?: string }>;
  /** The CSS (emit.ts places it). */
  root: string[];
  derived: string[];
  scopes: string[];
  when: Record<string, string[]>;
  rules: string[];
  keyframes: string[];
  /** For TypeScript and the catalog. */
  springs: Record<string, SpringSpec & { about: string }>;
  families: Array<Omit<Family, "layer"> & { changes: number }>;
  backdrops: Backdrop[];
  surfaces: Array<{ name: string; about: string; reads: string[] }>;
  texts: Array<{ name: string; about: string }>;
  /** The type tokens a family changes (its titles, headings and labels), with flat's value of each:
   *  a legibility type set writes its own over every family (build.ts). */
  retyped: Array<{ name: string; css: string }>;
  presets: Array<{ name: string; about: string }>;
  tiers: Tier[];
  /** Every text pair measured: the lowest ratio of each, where it was found. */
  measured: Array<{ what: string; family: string; mode: Mode; on: string; ratio: number; needs: number }>;
  problems: string[];
}

function readJson(file: string): Record<string, unknown> {
  return JSON.parse(readFileSync(file, "utf8")) as Record<string, unknown>;
}

function ext<T>(json: Record<string, unknown>, key: string): T | undefined {
  return (json.$extensions as Record<string, T> | undefined)?.[key];
}

/** Reads the recipe sources under `root` (`tokens/`) and writes what emit.ts needs. */
export function recipes(root: string, ctx: Context): RecipeBuild {
  const problems: string[] = [];
  const base: Layer = new Map();
  const add = (layer: Layer, raws: Raw[]) => {
    for (const raw of raws) {
      if (layer.has(raw.name)) problems.push(`${raw.file}: ${raw.name} is also in ${layer.get(raw.name)?.file}; a token is written once.`);
      if (layer === base && ctx.built.light.has(raw.name)) problems.push(`${raw.file}: ${raw.name} is already a token (Style Dictionary's); give this one another name.`);
      layer.set(raw.name, raw);
    }
  };

  // The composites that read roles by reference.
  const springs: RecipeBuild["springs"] = {};
  let keyframeSource: Record<string, Record<string, Record<string, string>>> = {};
  for (const file of readdirSync(`${root}/composite`).filter((f) => f.endsWith(".tokens.json")).sort()) {
    if (file === "elevation.tokens.json" || file === "type.tokens.json") continue;
    const path = `composite/${file}`;
    const json = readJson(`${root}/${path}`);
    keyframeSource = { ...keyframeSource, ...(ext<typeof keyframeSource>(json, "coldlight.keyframes") ?? {}) };
    const raws = flatten(json, path).flatMap((raw): Raw[] => {
      if (raw.type !== "spring") return [raw];
      const spec = raw.value as SpringSpec;
      if (!(spec.visualDuration > 0) || !(spec.bounce >= 0 && spec.bounce <= 1)) {
        problems.push(`${path}: ${raw.name} needs a visualDuration above 0 (seconds) and a bounce from 0 to 1.`);
        return [];
      }
      const role = raw.name.split(".").slice(1).join(".");
      springs[role] = { ...spec, about: raw.description };
      const { easing, ms } = linear(spec);
      return [
        { ...raw, type: "easing", value: easing, description: `${raw.description} As a CSS easing, over ${raw.name}-duration.` },
        { ...raw, name: `${raw.name}-duration`, type: "duration", value: `${ms}ms`, description: `How long ${raw.name} takes to settle. 0ms under reduced motion.` },
      ];
    });
    add(base, raws);
  }

  // The recipe tier: flat (the default family, which also holds the presets every family sets),
  // the surfaces, the backdrops and the effects tiers; the other families are scopes over it.
  const families: Family[] = [];
  const familyFiles = readdirSync(`${root}/recipe`).filter((f) => /^family\.[a-z-]+\.tokens\.json$/.test(f)).sort();
  if (!familyFiles.includes("family.flat.tokens.json")) problems.push("recipe/family.flat.tokens.json is missing: flat vector 2.0 is the default family.");
  for (const file of familyFiles) {
    const path = `recipe/${file}`;
    const json = readJson(`${root}/${path}`);
    const about = ext<{ label?: string; about?: string; original?: string; backdrop?: boolean }>(json, "coldlight.family");
    const name = /^family\.([a-z-]+)\./.exec(file)?.[1] as string;
    if (!about?.label || !about.about || !about.original) {
      problems.push(`${path} needs $extensions["coldlight.family"] with a label, an about and the original's name for it.`);
      continue;
    }
    const layer: Layer = new Map();
    if (name === "flat") add(base, flatten(json, path));
    else for (const raw of flatten(json, path)) layer.set(raw.name, raw);
    families.push({ name, label: about.label, about: about.about, original: about.original, needsBackdrop: Boolean(about.backdrop), layer });
  }
  const recipeFiles = readdirSync(`${root}/recipe`).filter((f) => f.endsWith(".tokens.json") && !f.startsWith("family.")).sort();
  const whenOverrides: Record<string, Record<string, unknown>> = {};
  const tierOverrides: Record<string, Record<string, unknown>> = {};
  const tiers: Tier[] = [];
  const backdrops: Backdrop[] = [];
  const surfaces: RecipeBuild["surfaces"] = [];
  const texts: RecipeBuild["texts"] = [];
  for (const file of recipeFiles) {
    const path = `recipe/${file}`;
    const json = readJson(`${root}/${path}`);
    add(base, flatten(json, path));
    for (const [scope, overrides] of Object.entries(ext<Record<string, Record<string, unknown>>>(json, "coldlight.when") ?? {})) {
      if (!WHEN[scope]) problems.push(`${path}: "${scope}" is no setting a scope answers; use one of ${Object.keys(WHEN).join(", ")}.`);
      whenOverrides[scope] = { ...whenOverrides[scope], ...overrides };
    }
    for (const tier of ext<Array<Tier & { sets?: Record<string, unknown> }>>(json, "coldlight.tiers") ?? []) {
      tiers.push({ name: tier.name, about: tier.about, blurred: tier.blurred, filtered: tier.filtered, loops: tier.loops });
      if (tier.sets) tierOverrides[tier.name] = tier.sets;
    }
    for (const [name, b] of Object.entries(ext<Record<string, { about: string; stops: string[] }>>(json, "coldlight.backdrops") ?? {})) {
      backdrops.push({ name, about: b.about, stops: b.stops });
    }
    for (const [name, about] of Object.entries(ext<Record<string, string>>(json, "coldlight.texts") ?? {})) texts.push({ name, about });
    for (const [name, s] of Object.entries(ext<Record<string, { about: string; reads?: string[] }>>(json, "coldlight.surfaces") ?? {})) {
      surfaces.push({ name, about: s.about, reads: s.reads ?? ["ink", "muted", "accent"] });
    }
  }
  const presetNames = [...new Set([...base.keys()].filter((n) => n.startsWith("preset.")).map((n) => n.split(".")[1] as string))];
  const flatJson = readJson(`${root}/recipe/family.flat.tokens.json`);
  const presetAbout = ext<Record<string, string>>(flatJson, "coldlight.presets") ?? {};
  const presets = presetNames.map((name) => ({ name, about: presetAbout[name] ?? "" }));
  for (const p of presets) if (!p.about) problems.push(`recipe/family.flat.tokens.json: preset ${p.name} needs a line in $extensions["coldlight.presets"] saying what it is for.`);

  // An override names a token that exists, and takes its type.
  const overrideLayer = (what: string, overrides: Record<string, unknown>): Layer => {
    const layer: Layer = new Map();
    for (const [name, value] of Object.entries(overrides)) {
      const target = base.get(name) ?? (ctx.built.light.get(name) ? { type: ctx.built.light.get(name)?.type ?? "" } : undefined);
      if (!target) {
        problems.push(`${what} sets ${name}, which no token file defines.`);
        continue;
      }
      layer.set(name, { name, type: target.type, value, description: "", file: what });
    }
    return layer;
  };
  for (const family of families) {
    for (const [name, raw] of family.layer) {
      const target = base.get(name) ?? (ctx.built.light.has(name) ? { type: ctx.built.light.get(name)?.type } : undefined);
      if (!target) problems.push(`${raw.file} sets ${name}, which flat (or another token file) does not define: a family changes tokens, it adds none.`);
      else raw.type = raw.type || (target.type ?? "");
    }
  }

  const fail = (fn: () => string, fallback = ""): string => {
    try {
      return fn();
    } catch (error) {
      problems.push((error as Error).message);
      return fallback;
    }
  };

  // The tokens themselves: literal ones once on :root, the rest on every scope root.
  const tokens: RecipeBuild["tokens"] = [];
  const root_: string[] = [];
  const derived: string[] = [];
  for (const raw of base.values()) {
    const css = fail(() => emitValue(raw, [base], ctx));
    (namesOthers(raw, [base], ctx) ? derived : root_).push(`${cssName(raw.name)}: ${css};`);
    const light = fail(() => resolve(raw.name, "light", [base], ctx));
    const dark = fail(() => resolve(raw.name, "dark", [base], ctx));
    tokens.push({
      name: raw.name,
      css: cssName(raw.name),
      layer: raw.file.startsWith("recipe/") ? "recipe" : "composite",
      type: raw.type,
      description: raw.description,
      value: light,
      ...(dark !== light ? { dark } : {}),
    });
  }

  // Each family's block, flat's values for everything any family changes first.
  const scopes: string[] = [];
  const changed = new Set(families.flatMap((f) => [...f.layer.keys()]));
  const declare = (names: Iterable<string>, scope: readonly Layer[]) =>
    [...names].flatMap((name) => {
      const raw = find(scope, name);
      return raw ? [`${cssName(name)}: ${fail(() => emitValue(raw, scope, ctx))};`] : [];
    });
  // Flat's own value of each: a recipe token's as it is declared, or Style Dictionary's as tokens.css has it.
  const flatValues = [...changed].flatMap((name) => {
    const raw = base.get(name);
    const value = raw ? fail(() => emitValue(raw, [base], ctx)) : ctx.declared.get(name);
    return value === undefined ? [] : [`${cssName(name)}: ${value};`];
  });
  // A flat section inside another family is flat again: flat's own values for everything the others change.
  if (flatValues.length) scopes.push(block('[data-family="flat"]', flatValues, "  "));
  for (const family of families.filter((f) => f.name !== "flat")) {
    scopes.push(block(`[data-family="${family.name}"]`, declare(family.layer.keys(), [base, family.layer]), "  "));
  }
  // The effects tiers: full where a section (or the person) asks for it, lite over everything.
  const tierLayers = Object.fromEntries(Object.entries(tierOverrides).map(([tier, sets]) => [tier, overrideLayer(`recipe tier ${tier}`, sets)]));
  for (const tier of ["full", "lite"]) {
    const layer = tierLayers[tier];
    if (!layer || layer.size === 0) continue;
    const selector = tier === "lite" ? `[data-fx="lite"], [data-fx="lite"] :is([data-family], [data-fx], [data-seeds])` : `[data-fx="${tier}"]`;
    scopes.push(block(selector, declare(layer.keys(), [base, layer]), "  "));
  }
  // The person's settings.
  const when: Record<string, string[]> = {};
  for (const [scope, overrides] of Object.entries(whenOverrides)) {
    const layer = overrideLayer(`recipe setting ${scope}`, overrides);
    when[scope] = declare(layer.keys(), [base, layer]);
  }

  // The rules that paint a scope.
  const rules: string[] = [];
  const paint = (selector: string, prefix: string) => {
    const lines: string[] = [];
    for (const [axis, property] of PAINT) {
      if (!base.has(`${prefix}.${axis}`)) continue;
      lines.push(`${property}: var(${cssName(`${prefix}.${axis}`)});`);
      if (axis === "edge") lines.push("border-style: solid;");
      if (axis === "filter") lines.unshift(`-webkit-backdrop-filter: var(${cssName(`${prefix}.${axis}`)});`);
    }
    if (lines.length) rules.push(block(selector, lines, "  "));
  };
  // A family's section stands on its family's ground (none in flat vector), under any backdrop.
  if (base.has("family.ground")) rules.push(block("[data-family]", [`background-color: var(${cssName("family.ground")});`], "  "));
  for (const s of surfaces) paint(`[data-surface="${s.name}"]`, `surface.${s.name}`);
  for (const t of texts) {
    const lines = [
      ["font", "font"],
      ["tracking", "letter-spacing"],
      ["case", "text-transform"],
      ["ink", "color"],
    ]
      .filter(([axis]) => base.has(`text.${t.name}.${axis}`))
      .map(([axis, property]) => `${property}: var(${cssName(`text.${t.name}.${axis}`)});`);
    rules.push(block(`[data-text="${t.name}"]`, ["margin: 0;", ...lines], "  "));
  }
  for (const p of presets) {
    paint(`[data-depth="${p.name}"]`, `preset.${p.name}`);
    // A preset with a halo draws it on its own layer, still at the standard tier and breathing at
    // the full one: only its opacity moves, never the shadow (ADR 0015 point 3).
    const halo = `preset.${p.name}.halo`;
    if (!base.has(halo)) continue;
    rules.push(
      block(`[data-depth="${p.name}"]`, ["position: relative;"], "  "),
      block(
        `[data-depth="${p.name}"]::after`,
        [
          "position: absolute;",
          "inset: 0;",
          "border-radius: inherit;",
          `box-shadow: var(${cssName(halo)});`,
          'content: "";',
          "pointer-events: none;",
          `animation: var(${cssName("loop.glow-pulse")});`,
          `animation-play-state: var(${cssName("fx.ambient")});`,
        ],
        "  ",
      ),
    );
  }
  for (const b of backdrops) {
    const lines = [
      ["base", "background-color"],
      ["image", "background-image"],
      ["size", "background-size"],
      ["position", "background-position"],
      ["attachment", "background-attachment"],
    ]
      .filter(([axis]) => base.has(`backdrop.${b.name}.${axis}`))
      .map(([axis, property]) => `${property}: var(${cssName(`backdrop.${b.name}.${axis}`)});`);
    rules.push(block(`[data-backdrop="${b.name}"]`, lines, "  "));
  }
  // The inverse surface paints the other mode: everything inside follows by its colour scheme.
  rules.push(
    block('[data-mode="light"] [data-surface="inverse"]', ["color-scheme: dark;"], "  "),
    block('[data-mode="dark"] [data-surface="inverse"]', ["color-scheme: light;"], "  "),
    block("@media (prefers-color-scheme: light)", [], "  ").replace("{\n\n  }", `{\n${block(':root:not([data-mode]) [data-surface="inverse"]', ["color-scheme: dark;"], "    ")}\n  }`),
    block("@media (prefers-color-scheme: dark)", [], "  ").replace("{\n\n  }", `{\n${block(':root:not([data-mode]) [data-surface="inverse"]', ["color-scheme: light;"], "    ")}\n  }`),
    // Forced colours: the system's colours, every edge kept so no shape or state rests on a fill.
    block("@media (forced-colors: active)", [], "  ").replace(
      "{\n\n  }",
      `{\n${block("[data-surface], [data-depth]", ["border: var(--cl-line-thin) solid CanvasText;", "backdrop-filter: none;", "-webkit-backdrop-filter: none;"], "    ")}\n${block("[data-backdrop]", ["background-image: none;"], "    ")}\n  }`,
    ),
  );

  // The ambient keyframes: only transform and opacity move (ADR 0015 point 5).
  const keyframes = Object.entries(keyframeSource).map(([name, frames]) => {
    const body = Object.entries(frames).map(([at, props]) => {
      for (const property of Object.keys(props)) {
        if (property !== "transform" && property !== "opacity") problems.push(`keyframes ${name}: ${property} moves; only transform and opacity may (ADR 0015).`);
      }
      return block(at, Object.entries(props).map(([p, v]) => `${p}: ${v};`), "  ");
    });
    return `@keyframes cl-${name} {\n${body.join("\n")}\n}`;
  });

  // Measured: every text role on every preset and surface, in every family and mode, over the page
  // and every backdrop stop where the fill lets them show through.
  const measured: RecipeBuild["measured"] = [];
  const TEXT: Array<[string, string]> = [
    ["ink", ""],
    ["muted", "color.fg.muted"],
    ["accent", "color.accent.fg"],
  ];
  const scopesToMeasure: Array<{ label: string; layers: Layer[] }> = [
    { label: "flat", layers: [base] },
    ...families.filter((f) => f.name !== "flat").map((f) => ({ label: f.name, layers: [base, f.layer] })),
    ...Object.entries(whenOverrides).map(([scope, o]) => ({ label: `flat, ${scope}`, layers: [base, overrideLayer(`recipe setting ${scope}`, o)] })),
    ...Object.entries(tierLayers).map(([tier, layer]) => ({ label: `flat, ${tier}`, layers: [base, layer] })),
  ];
  for (const { label, layers } of scopesToMeasure) {
    for (const mode of BOTH) {
      const v = (name: string) => fail(() => resolve(name, mode, layers, ctx), "#808080");
      const page = v("color.bg.page");
      const behind: Array<{ on: string; color: string }> = [{ on: "the page", color: page }];
      for (const b of backdrops) {
        // A backdrop that draws nothing of its own (no ground, or a clear one) is the page.
        const drawn = base.has(`backdrop.${b.name}.base`) ? v(`backdrop.${b.name}.base`) : "rgba(0, 0, 0, 0)";
        const backdropBase = fail(() => (parse(drawn).a < 1 ? over(page, drawn) : drawn), page);
        const stops = b.stops.map((stop) => v(stop.replace(/^\{|\}$/g, "")));
        const here = [{ on: `${b.name}'s ground`, color: backdropBase }];
        for (const [i, stop] of stops.entries()) here.push({ on: `${b.name}'s ${b.stops[i]}`, color: fail(() => over(backdropBase, stop), backdropBase) });
        if (stops.length > 1) here.push({ on: `${b.name}'s stops together`, color: fail(() => over(backdropBase, ...stops), backdropBase) });
        behind.push(...here);
        // A section's own heading and its links sit on its backdrop with no surface between: the ink
        // and the accent are measured on every stop of it, alone and together. Quieter words sit on a
        // surface (a veil at the least), measured below.
        for (const [role, name] of [["ink", "color.fg.default"], ["accent", "color.accent.fg"]] as const) {
          const ink = v(name);
          const worst = here.map((g) => ({ on: g.on, ratio: Number(fail(() => String(contrast(ink, g.color)), "0")) })).sort((x, y) => x.ratio - y.ratio)[0];
          if (!worst) continue;
          measured.push({ what: `${role} on backdrop ${b.name}`, family: label, mode, on: worst.on, ratio: Number(worst.ratio.toFixed(2)), needs: 4.5 });
          if (worst.ratio < 4.5) {
            problems.push(
              `${label}, ${mode}: ${role} text (${ink}) straight on backdrop ${b.name} over ${worst.on} is ${worst.ratio.toFixed(2)}:1; text needs 4.5:1. ` +
                `Make its halos or lines fainter (palette.seeds.json, tints).`,
            );
          }
        }
      }
      const targets = [
        ...presets.map((p) => ({ what: `preset ${p.name}`, prefix: `preset.${p.name}`, reads: ["ink", "muted", "accent"] })),
        ...surfaces.filter((s) => base.has(`surface.${s.name}.fill`)).map((s) => ({ what: `surface ${s.name}`, prefix: `surface.${s.name}`, reads: s.reads })),
      ];
      for (const target of targets) {
        const fill = v(`${target.prefix}.fill`);
        const translucent = fail(() => String(parse(fill).a < 1), "false") === "true";
        // Every colour its image draws over the fill (a chrome sheen, glass's light, scan lines) is
        // a face words may land on too.
        const image = find(layers, `${target.prefix}.image`) ? v(`${target.prefix}.image`) : "none";
        const stops = [...image.matchAll(/#[0-9a-f]{6}\b|rgba?\([^)]*\)/gi)].map((m) => m[0]);
        for (const [role, name] of TEXT.filter(([role]) => target.reads.includes(role))) {
          const ink = v(name || `${target.prefix}.ink`);
          let worst: { on: string; ratio: number } | undefined;
          for (const ground of translucent ? behind : [{ on: "its fill", color: fill }]) {
            const face = translucent ? fail(() => over(ground.color, fill), ground.color) : fill;
            const faces = [{ on: ground.on, color: face }, ...stops.map((stop) => ({ on: `${ground.on}, under its image's ${stop}`, color: fail(() => over(face, stop), face) }))];
            for (const f of faces) {
              const ratio = Number(fail(() => String(contrast(ink, f.color)), "0"));
              if (!worst || ratio < worst.ratio) worst = { on: f.on, ratio };
            }
          }
          if (!worst) continue;
          measured.push({ what: `${role} on ${target.what}`, family: label, mode, on: worst.on, ratio: Number(worst.ratio.toFixed(2)), needs: 4.5 });
          if (worst.ratio < 4.5) {
            problems.push(
              `${label}, ${mode}: ${role} text (${ink}) on ${target.what} (${fill}) over ${worst.on} is ${worst.ratio.toFixed(2)}:1; text needs 4.5:1. ` +
                `Make ${target.prefix}.fill denser or point its ink at a stronger role.`,
            );
          }
        }
      }
    }
  }

  const typeish = (name: string) => name.startsWith("type.") || /^text\..+\.font$/.test(name);
  const retyped = [...changed].filter(typeish).flatMap((name) => {
    const raw = base.get(name);
    const css = raw ? fail(() => emitValue(raw, [base], ctx)) : ctx.declared.get(name);
    return css === undefined ? [] : [{ name, css }];
  });

  return {
    tokens,
    root: root_,
    derived,
    scopes,
    when,
    rules,
    keyframes,
    springs,
    families: families.map(({ layer, ...f }) => ({ ...f, changes: layer.size })),
    backdrops,
    surfaces,
    texts,
    retyped,
    presets,
    tiers,
    measured,
    problems,
  };
}

/** The settings scopes in the order they are written: the later wins. */
export const WHEN_ORDER = Object.keys(WHEN);

export function whenBlock(scope: string, lines: string[]): string {
  const where = WHEN[scope];
  if (!where || lines.length === 0) return "";
  return `  ${where.open} {\n${block(SCOPE_ROOTS, lines, "    ")}\n  }`;
}

/** TypeScript for stories, tests and the catalog: the families, backdrops, surfaces, presets and tiers. */
export function recipesTs(build: RecipeBuild): string {
  const families = build.families.map(({ name, label, about, original, needsBackdrop }) => ({ name, label, about, original, needsBackdrop }));
  return [
    "// Generated by apps/web/scripts/tokens/build.ts from tokens/recipe/. Do not edit.",
    "/** Every visual family a scope can choose with data-family (ADR 0014), the default first. */",
    `export const families = ${JSON.stringify(families, null, 2)} as const;`,
    "",
    "/** Every backdrop a section can sit its content over with data-backdrop (ADR 0014 point 4). */",
    `export const backdrops = ${JSON.stringify(build.backdrops.map(({ name, about }) => ({ name, about })), null, 2)} as const;`,
    "",
    "/** Every surface recipe (data-surface, ui.md U23). */",
    `export const surfaces = ${JSON.stringify(build.surfaces, null, 2)} as const;`,
    "",
    "/** Every text recipe (data-text): the steps of a card's or a section's words. */",
    `export const texts = ${JSON.stringify(build.texts, null, 2)} as const;`,
    "",
    "/** Every preset a family draws (data-depth, the original's six depth variants). */",
    `export const presets = ${JSON.stringify(build.presets, null, 2)} as const;`,
    "",
    "/** The effects tiers (data-fx, ADR 0015 point 2) and what each may draw in one viewport. */",
    `export const tiers = ${JSON.stringify(build.tiers, null, 2)} as const;`,
    "",
    "export type FamilyName = (typeof families)[number][\"name\"];",
    "export type BackdropName = (typeof backdrops)[number][\"name\"];",
    "export type SurfaceName = (typeof surfaces)[number][\"name\"];",
    "export type PresetName = (typeof presets)[number][\"name\"];",
    "export type TextName = (typeof texts)[number][\"name\"];",
    "export type TierName = (typeof tiers)[number][\"name\"];",
    "",
  ].join("\n");
}
