import { describe, expect, it } from "vitest";
import { contrast, over } from "./contrast.ts";
import { cssName, emitValue, flatten, resolve, text, type Context, type Layer } from "./recipes.ts";

const ctx: Context = {
  built: {
    light: new Map([
      ["color.depth.key", { value: "rgba(14, 29, 23, 0.16)", type: "color" }],
      ["line.thin", { value: "0.0625rem", type: "dimension" }],
    ]),
    dark: new Map([
      ["color.depth.key", { value: "rgba(2, 10, 6, 0.55)", type: "color" }],
      ["line.thin", { value: "0.0625rem", type: "dimension" }],
    ]),
  },
  declared: new Map([["color.depth.key", "light-dark(rgba(14, 29, 23, 0.16), rgba(2, 10, 6, 0.55))"]]),
  primitives: new Map([["scale.radius.2", "0.125rem"]]),
};

const layer = (raws: ReturnType<typeof flatten>): Layer => new Map(raws.map((r) => [r.name, r]));

describe("the recipe engine", () => {
  it("reads a DTCG tree, each token taking its group's type", () => {
    const raws = flatten({ depth: { $type: "shadow", part: { key: { $value: "0 1px 2px {color.depth.key}" } }, ground: { $value: "none" } } }, "f.json");
    expect(raws.map((r) => [r.name, r.type])).toEqual([
      ["depth.part.key", "shadow"],
      ["depth.ground", "shadow"],
    ]);
  });

  it("writes shadow layers and easings as CSS", () => {
    expect(text({ color: "{c}", offsetX: "0", offsetY: "1px", blur: "2px", spread: "0", inset: true }, "shadow")).toBe("inset 0 1px 2px 0 {c}");
    expect(text([0.2, 0, 0, 1], "cubicBezier")).toBe("cubic-bezier(0.2, 0, 0, 1)");
  });

  it("keeps a reference to another token as var(), so its scope works it out, and writes a primitive's value", () => {
    const base = layer(flatten({ depth: { $type: "shadow", key: { $value: "0 {line.thin} {scale.radius.2} {color.depth.key}" } } }, "f.json"));
    expect(emitValue(base.get("depth.key") as never, [base], ctx)).toBe("0 var(--cl-line-thin) 0.125rem var(--cl-color-depth-key)");
  });

  it("refuses a reference to nothing", () => {
    const base = layer(flatten({ x: { $type: "string", $value: "{no.such}" } }, "f.json"));
    expect(() => emitValue(base.get("x") as never, [base], ctx)).toThrow(/no token/);
  });

  it("resolves a value in each mode, a family's layer winning over the base", () => {
    const base = layer(flatten({ depth: { $type: "shadow", key: { $value: "0 4px 8px {color.depth.key}" }, raised: { $value: "{depth.key}" } } }, "f.json"));
    const retro = layer(flatten({ depth: { $type: "shadow", key: { $value: "4px 4px 0 0 {color.depth.key}" } } }, "retro.json"));
    expect(resolve("depth.raised", "dark", [base], ctx)).toBe("0 4px 8px rgba(2, 10, 6, 0.55)");
    expect(resolve("depth.raised", "light", [base, retro], ctx)).toBe("4px 4px 0 0 rgba(14, 29, 23, 0.16)");
  });

  it("names each token's custom property as the rest of the build does", () => {
    expect(cssName("preset.elevated.fill")).toBe("--cl-preset-elevated-fill");
  });
});

describe("contrast over what is behind", () => {
  it("composites a translucent layer over an opaque one", () => {
    expect(over("#000000", "rgba(255, 255, 255, 0.5)")).toBe("#808080");
    expect(over("#ffffff", "rgba(0, 0, 0, 0)")).toBe("#ffffff");
  });

  it("measures text only on what is opaque, and refuses to guess what is behind glass", () => {
    expect(contrast("#000000", "#ffffff")).toBeCloseTo(21, 0);
    expect(() => contrast("#000000", "rgba(255, 255, 255, 0.5)")).toThrow(/over what it is drawn on/);
    expect(() => over("rgba(0, 0, 0, 0.5)", "#ffffff")).toThrow(/opaque/);
  });
});
