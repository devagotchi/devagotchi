// Component variants as data (components D8, ui.md U23). A file in tokens/component/ gives one
// component's variants: its tokens nest by the component's axes (button.<tone>.<emphasis>), then a
// state (rest, lit) and a layer (surface, edge, label, icon, wave, sheen), each a colour role, so
// light and dark come with it. Its `$extensions["devagotchi.variants"]` says how:
//   attribute  the data attribute that selects a variant on the component's element;
//   axes       what each level of nesting is (the component's props);
//   states     the states each variant gives, `rest` first;
//   layers     the layers a state may give;
//   cssNames   a layer's custom property when it is not the layer's own name;
//   shared     states every variant takes on, each with the attribute condition that sets it.
// From the built tokens this writes each variant's block (the layers as custom properties: `--edge`
// at rest, `--edge-lit` lit), each shared state's block, and, on every variant, each shared state's
// rest layers under its name (`--surface-toggle-on`) so a component can name the colour a state
// turns to; then the variants' list for TypeScript, and the problems: a label under
// 4.5:1 or an icon under 3:1 (WCAG 2.2 1.4.3 and 1.4.11) on its surface, in a state and a mode. A
// surface that draws nothing is checked on every ground it may stand on.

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
}

export interface Built {
  name: string;
  css: string;
  value: string;
  dark?: string;
}

/** The text a label needs on its surface, and an icon (a graphic that carries meaning). */
export const LABEL_CONTRAST = 4.5;
export const ICON_CONTRAST = 3;

/** One component file's spec, from its JSON: the first key is the component. */
export function specOf(json: Record<string, unknown>): VariantSpec | undefined {
  const [component, tree] = Object.entries(json).find(([key]) => !key.startsWith("$")) ?? [];
  const declared = (tree as { $extensions?: Record<string, Omit<VariantSpec, "component">> } | undefined)?.$extensions?.[
    "devagotchi.variants"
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

/** Why a variant cannot ship: each label and icon under its contrast on its surface. */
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
  for (const mode of ["light", "dark"] as const) {
    const at = (name: string) => byMode[mode].get(name);
    for (const prefix of prefixes) {
      for (const state of spec.states) {
        const surfaces = ["surface", "surface-end"]
          .map((layer) => at(`${prefix}.${state}.${layer}`) ?? (layer === "surface" ? at(`${prefix}.${spec.states[0]}.surface`) : undefined))
          .filter((t): t is Built => t !== undefined);
        const behind = surfaces.flatMap((s) =>
          drawsNothing(s.value) ? grounds.map((g) => ({ name: `${g} (behind a surface that draws nothing)`, value: at(g)?.value ?? "" })) : [{ name: s.name, value: s.value }],
        );
        for (const [layer, needs] of [["label", LABEL_CONTRAST], ["icon", ICON_CONTRAST]] as const) {
          const fg = at(`${prefix}.${state}.${layer}`) ?? at(`${prefix}.${spec.states[0]}.${layer}`);
          if (!fg) continue;
          for (const bg of behind) {
            const ratio = contrast(fg.value, bg.value);
            if (ratio < needs) {
              problems.push(
                `${mode}: ${prefix} ${state}: its ${layer} ${fg.value} on ${bg.name} ${bg.value} is ${ratio.toFixed(2)}:1; ` +
                  `${layer === "icon" ? "an icon" : "a label"} needs ${needs}:1. Point the ${layer} or the surface at another role in tokens/component/${spec.component}.tokens.json.`,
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
    "// Generated by ui/scripts/tokens/build.ts from tokens/component/. Do not edit.",
    "/** Each component's variants (components D8): its axis values joined by `-`. */",
    `export const variants = ${JSON.stringify(lists, null, 2)} as const;`,
    "",
    ...Object.keys(lists).map(
      (c) => `export type ${c[0]?.toUpperCase()}${c.slice(1)}Variant = (typeof variants)[${JSON.stringify(c)}][number];`,
    ),
    "",
  ].join("\n");
}
