import { describe, expect, it } from "vitest";
import { drawsNothing, specGaps, specOf, variantBlocks, variantProblems, variantsOf, variantsTs, type Built, type VariantSpec } from "./variants.ts";

const spec: VariantSpec = {
  component: "chip",
  attribute: "data-cl-chip",
  axes: ["tone"],
  states: ["rest", "lit"],
  layers: ["surface", "label", "icon", "sheen"],
  cssNames: { sheen: "sheen-color" },
  shared: { on: 'data-cl-chip-state="on"' },
  contrast: [
    { layer: "label", on: ["surface"], needs: 4.5, as: "a label" },
    { layer: "icon", on: ["surface"], needs: 3, as: "an icon" },
  ],
};

const t = (name: string, value: string, dark?: string): Built => ({ name, css: `--cl-${name.replaceAll(".", "-")}`, value, dark });

const tokens = [
  t("chip.calm.rest.surface", "#f8fcf2"),
  t("chip.calm.rest.label", "#11211a"),
  t("chip.calm.rest.icon", "#4a5e50"),
  t("chip.calm.rest.sheen", "rgba(204, 252, 147, 0.16)"),
  t("chip.calm.lit.surface", "#e2eed6"),
  t("chip.calm.lit.label", "#2b6a12"),
  t("chip.bare.rest.surface", "rgba(0, 0, 0, 0)"),
  t("chip.bare.rest.label", "#11211a"),
  t("chip.on.rest.surface", "#ddf7be"),
  t("chip.on.rest.label", "#11211a"),
  t("color.bg.page", "#ecf4e2"),
  t("color.bg.surface", "#f8fcf2"),
];

const modes = (list: Built[]) => ({ light: new Map(list.map((x) => [x.name, x])), dark: new Map(list.map((x) => [x.name, x])) });

describe("component variants as data", () => {
  it("reads a component file's spec, and only one that declares it", () => {
    expect(specOf({ $description: "x", chip: { $extensions: { "devagotchi.variants": { ...spec, component: undefined } } } })?.component).toBe("chip");
    expect(specOf({ chip: { calm: {} } })).toBeUndefined();
  });

  it("refuses a declaration without what is read on what, or naming a layer it does not have", () => {
    expect(specGaps(spec)).toEqual([]);
    expect(specGaps({ ...spec, contrast: [] })).toEqual(["chip: its declaration needs contrast."]);
    expect(specGaps({ ...spec, contrast: [{ layer: "knob", on: ["track"], needs: 3, as: "the knob" }] })).toEqual([
      "chip: its contrast names knob, which is not one of its layers.",
      "chip: its contrast names track, which is not one of its layers.",
    ]);
    expect(specGaps({ ...spec, contrast: [{ layer: "label", on: ["surface"], needs: 2, as: "a label" }] })).toEqual([
      "chip: a label needs at least 3:1 (WCAG 2.2 1.4.11).",
    ]);
  });

  it("lists each variant once, in order, without the shared states", () => {
    expect(variantsOf(spec, tokens)).toEqual(["calm", "bare"]);
  });

  it("gives each variant its layers as properties, rest plain and lit suffixed, renamed where a layer says", () => {
    const [calm, , named, on] = variantBlocks(spec, tokens);
    expect(named).toContain("[data-cl-chip] {");
    expect(named).toContain("--surface-on: var(--cl-chip-on-rest-surface);");
    expect(calm).toContain('[data-cl-chip="calm"] {');
    expect(calm).toContain("--surface: var(--cl-chip-calm-rest-surface);");
    expect(calm).toContain("--surface-lit: var(--cl-chip-calm-lit-surface);");
    expect(calm).toContain("--sheen-color: var(--cl-chip-calm-rest-sheen);");
    expect(calm).not.toContain("--sheen:");
    expect(on).toContain('[data-cl-chip][data-cl-chip-state="on"] {');
    expect(on).toContain("--label: var(--cl-chip-on-rest-label);");
  });

  it("passes readable variants, and checks a surface that draws nothing on every ground", () => {
    expect(drawsNothing("rgba(0, 0, 0, 0)")).toBe(true);
    expect(drawsNothing("rgba(0, 0, 0, 0.5)")).toBe(false);
    expect(drawsNothing("#f8fcf2")).toBe(false);
    expect(variantProblems(spec, modes(tokens), ["color.bg.page", "color.bg.surface"])).toEqual([]);
  });

  it("refuses a label or an icon under its contrast, naming the variant, state, mode and ratio", () => {
    const faint = tokens.map((x) => (x.name === "chip.calm.lit.label" ? t(x.name, "#a3bfab") : x.name === "chip.calm.rest.icon" ? t(x.name, "#d0e0c2") : x));
    const problems = variantProblems(spec, modes(faint), ["color.bg.page"]);
    expect(problems.some((p) => /light: chip\.calm lit: its label #a3bfab on chip\.calm\.lit\.surface #e2eed6 is 1\.\d+:1; a label needs 4\.5:1/.test(p))).toBe(true);
    expect(problems.some((p) => /chip\.calm rest: its icon #d0e0c2 .* an icon needs 3:1/.test(p))).toBe(true);
    const bare = tokens.map((x) => (x.name === "chip.bare.rest.label" ? t(x.name, "#e2eed6") : x));
    expect(variantProblems(spec, modes(bare), ["color.bg.page"]).some((p) => p.includes("behind a layer that draws nothing"))).toBe(true);
  });

  it("checks a layer on the grounds the component stands on, when its contrast says ground", () => {
    const edged: VariantSpec = { ...spec, contrast: [{ layer: "label", on: ["ground"], needs: 3, as: "the edge" }] };
    expect(variantProblems(edged, modes(tokens), ["color.bg.page", "color.bg.surface"])).toEqual([]);
    const faint = tokens.map((x) => (x.name === "chip.calm.rest.label" ? t(x.name, "#dfe9d4") : x));
    const problems = variantProblems(edged, modes(faint), ["color.bg.page", "color.bg.surface"]);
    expect(problems.some((p) => /chip\.calm rest: its label #dfe9d4 on color\.bg\.page #ecf4e2 is 1\.\d+:1; the edge needs 3:1/.test(p))).toBe(true);
    expect(problems.some((p) => p.includes("on color.bg.surface #f8fcf2"))).toBe(true);
  });

  it("writes the variants as a TypeScript list and type", () => {
    const out = variantsTs({ chip: ["calm", "bare"] });
    expect(out).toContain('"chip": [\n    "calm",\n    "bare"\n  ]');
    expect(out).toContain('export type ChipVariant = (typeof variants)["chip"][number];');
  });
});
