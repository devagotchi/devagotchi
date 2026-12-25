// Component variants as data (components D8, ui.md U23). A file in tokens/component/ gives one
// component's variants: its tokens nest by the component's axes (button.<tone>.<emphasis>), then a
// state (rest, lit) and a layer (surface, edge, label, icon, wave, sheen), each a colour role, so
// light and dark come with it. Its `$extensions["coldlight.variants"]` says how:
//   attribute  the data attribute that selects a variant on the component's element;
//   axes       what each level of nesting is (the component's props);
//   states     the states each variant gives, `rest` first;
//   layers     the layers a state may give;
//   cssNames   a layer's custom property when it is not the layer's own name;
//   shared     states every variant takes on, each with the attribute condition that sets it;
//   contrast   what is read on what: each layer a person must see (a label, an icon, a switch's
//              knob), the layers it is drawn over (the first its base, which a state that does
//              not give keeps from rest; the others drawn only where the state gives them, as a
//              gradient's end) or `ground`, the grounds the component stands on, and the ratio it
//              needs (WCAG 2.2: 4.5:1 for text, 1.4.3; 3:1 for a graphic or a control's edge,
//              1.4.11), named as the problem calls it.
// From the built tokens this writes each variant's block (the layers as custom properties: `--edge`
// at rest, `--edge-lit` lit), each shared state's block, and, on every variant, each shared state's
// rest layers under its name (`--surface-toggle-on`) so a component can name the colour a state
// turns to; then the variants' list for TypeScript, and the problems: each pair its contrast
// declares under its ratio, in a state and a mode. A layer behind that draws nothing is checked on
// every ground it may stand on.

import { block } from "./emit.ts";
import { contrast } from "./contrast.ts";

export interface VariantSpec {
  component: string;
  attribute: string;
  axes: string[];
  states: string[];
  layers: string[];
  cssNames?: Record<string, string>;
  shared?: Record<string, string>;
  contrast: Contrast[];
}

/** One thing a person must be able to see on what it is drawn over. */
export interface Contrast {
  /** The layer read. */
  layer: string;
  /** What it is drawn over: layers of the same state, the first its base, or `ground`. */
  on: string[];
  /** The ratio it needs: 4.5 for text, 3 for a graphic or a control's edge. */
  needs: number;
  /** What the problem calls it: "a label", "an icon", "the knob". */
  as: string;
}

/** The grounds a component stands on, as a contrast's `on` names them. */
export const GROUND = "ground";

export interface Built {
  name: string;
  css: string;
  value: string;
  dark?: string;
}

/** What a component file's declaration lacks: the build refuses it. */
export function specGaps(spec: VariantSpec): string[] {
  const gaps: string[] = [];
  for (const key of ["attribute", "axes", "states", "layers", "contrast"] as const) {
    if (!spec[key] || (Array.isArray(spec[key]) && spec[key].length === 0)) gaps.push(`${spec.component}: its declaration needs ${key}.`);
  }
  for (const pair of spec.contrast ?? []) {
    for (const layer of [pair.layer, ...pair.on.filter((on) => on !== GROUND)]) {
      if (!spec.layers.includes(layer)) gaps.push(`${spec.component}: its contrast names ${layer}, which is not one of its layers.`);
    }
    if (!(pair.needs >= 3)) gaps.push(`${spec.component}: ${pair.as} needs at least 3:1 (WCAG 2.2 1.4.11).`);
  }
  return gaps;
}

/** One component file's spec, from its JSON: the first key is the component. */
export function specOf(json: Record<string, unknown>): VariantSpec | undefined {
  const [component, tree] = Object.entries(json).find(([key]) => !key.startsWith("$")) ?? [];
  const declared = (tree as { $extensions?: Record<string, Omit<VariantSpec, "component">> } | undefined)?.$extensions?.[
    "coldlight.variants"
  ];
  // The component is the file's own key, whatever the declaration says.
  return component && declared ? { ...declared, component } : undefined;
}

/** Each variant's name (its axis values joined by `-`), in the file's order. */
export function variantsOf(spec: VariantSpec, tokens: Built[]): string[] {
  const shared = new Set(Object.keys(spec.shared ?? {}));
  const seen: string[] = [];
  for (const token of tokens) {
    const parts = token.name.split(".");
    if (parts[0] !== spec.component) continue;
    const path = parts.slice(1, 1 + spec.axes.length);
    if (shared.has(path[0] ?? "") || path.length < spec.axes.length) continue;
    const name = path.join("-");
    if (!seen.includes(name)) seen.push(name);
  }
  return seen;
}

const property = (spec: VariantSpec, layer: string, state: string) =>
  `--${spec.cssNames?.[layer] ?? layer}${state === spec.states[0] ? "" : `-${state}`}`;

function layersOf(spec: VariantSpec, tokens: Built[], prefix: string): Array<{ property: string; css: string }> {
  const out: Array<{ property: string; css: string }> = [];
  for (const state of spec.states) {
    for (const layer of spec.layers) {
      const token = tokens.find((t) => t.name === `${prefix}.${state}.${layer}`);
      if (token) out.push({ property: property(spec, layer, state), css: token.css });
    }
  }
  return out;
}

/** Each variant's block, then each shared state's, for tokens.css. */
export function variantBlocks(spec: VariantSpec, tokens: Built[]): string[] {
  const blocks = variantsOf(spec, tokens).map((variant) =>
    block(
      `[${spec.attribute}="${variant}"]`,
      layersOf(spec, tokens, `${spec.component}.${variant.split("-").join(".")}`).map((l) => `${l.property}: var(${l.css});`),
      "  ",
    ),
  );
  const named = Object.keys(spec.shared ?? {}).flatMap((state) =>
    spec.layers.flatMap((layer) => {
      const token = tokens.find((t) => t.name === `${spec.component}.${state}.${spec.states[0]}.${layer}`);
      return token ? [`--${spec.cssNames?.[layer] ?? layer}-${state}: var(${token.css});`] : [];
    }),
  );
  if (named.length) blocks.push(block(`[${spec.attribute}]`, named, "  "));
  for (const [state, condition] of Object.entries(spec.shared ?? {})) {
    blocks.push(
      block(
        `[${spec.attribute}][${condition}]`,
        layersOf(spec, tokens, `${spec.component}.${state}`).map((l) => `${l.property}: var(${l.css});`),
        "  ",
      ),
    );
  }
  return blocks;
}

/** Whether a colour draws nothing: an alpha of 0. */
export function drawsNothing(value: string): boolean {
  const alpha = /rgba?\([^)]*,\s*([0-9.]+)\s*\)/i.exec(value)?.[1];
  return alpha !== undefined && Number(alpha) === 0;
}

/** Why a variant cannot ship: each pair its contrast declares, under its ratio, in a state and a mode. */
export function variantProblems(
  spec: VariantSpec,
  byMode: Record<"light" | "dark", Map<string, Built>>,
  grounds: string[],
): string[] {
  const problems: string[] = [];
  const tokens = [...byMode.light.values()];
  const prefixes = [
    ...variantsOf(spec, tokens).map((v) => `${spec.component}.${v.split("-").join(".")}`),
    ...Object.keys(spec.shared ?? {}).map((s) => `${spec.component}.${s}`),
  ];
  const [rest] = spec.states;
  for (const mode of ["light", "dark"] as const) {
    const at = (name: string) => byMode[mode].get(name);
    const onGrounds = (why: string) => grounds.map((g) => ({ name: `${g}${why}`, value: at(g)?.value ?? "" }));
    for (const prefix of prefixes) {
      for (const state of spec.states) {
        for (const pair of spec.contrast) {
          const fg = at(`${prefix}.${state}.${pair.layer}`) ?? at(`${prefix}.${rest}.${pair.layer}`);
          if (!fg) continue;
          const behind = pair.on.flatMap((layer, i) => {
            if (layer === GROUND) return onGrounds("");
            const bg = at(`${prefix}.${state}.${layer}`) ?? (i === 0 ? at(`${prefix}.${rest}.${layer}`) : undefined);
            if (!bg) return [];
            return drawsNothing(bg.value) ? onGrounds(" (behind a layer that draws nothing)") : [{ name: bg.name, value: bg.value }];
          });
          for (const bg of behind) {
            const ratio = contrast(fg.value, bg.value);
            if (ratio < pair.needs) {
              problems.push(
                `${mode}: ${prefix} ${state}: its ${pair.layer} ${fg.value} on ${bg.name} ${bg.value} is ${ratio.toFixed(2)}:1; ` +
                  `${pair.as} needs ${pair.needs}:1. Point the ${pair.layer} or what it is drawn over at another role in tokens/component/${spec.component}.tokens.json.`,
              );
            }
          }
        }
      }
    }
  }
  return problems;
}

/** The variants' names for TypeScript and the catalog. */
export function variantsTs(lists: Record<string, string[]>): string {
  return [
    "// Generated by apps/web/scripts/tokens/build.ts from tokens/component/. Do not edit.",
    "/** Each component's variants (components D8): its axis values joined by `-`. */",
    `export const variants = ${JSON.stringify(lists, null, 2)} as const;`,
    "",
    ...Object.keys(lists).map(
      (c) => `export type ${c[0]?.toUpperCase()}${c.slice(1)}Variant = (typeof variants)[${JSON.stringify(c)}][number];`,
    ),
    "",
  ].join("\n");
}
