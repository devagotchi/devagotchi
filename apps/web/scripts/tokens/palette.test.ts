import { readFileSync } from "node:fs";
import Color from "colorjs.io";
import { describe, expect, it } from "vitest";
import { STEPS, paletteTokens, scale, type Seeds } from "./palette.ts";

const seeds = JSON.parse(readFileSync("src/coldlight/tokens/primitive/palette.seeds.json", "utf8")) as Seeds;
const lightness = (hex: string) => new Color(hex).to("oklch").coords[0] ?? 0;

describe("the palette", () => {
  it("gives every scale twelve steps, each darker than the one before", () => {
    for (const [name, seed] of Object.entries(seeds.scales)) {
      const steps = scale(name, seed);
      expect(steps, name).toHaveLength(STEPS);
      steps.slice(1).forEach((step, i) => expect(lightness(step.hex), `${name} ${i + 2}`).toBeLessThan(lightness(steps[i]!.hex)));
    }
  });

  it("keeps every value the approved look uses at its step, marks the seed, and generates the rest", () => {
    for (const [name, seed] of Object.entries(seeds.scales)) {
      const steps = scale(name, seed);
      for (const [step, hex] of Object.entries(seed.keep)) {
        expect(steps[Number(step) - 1]?.hex, `${name} ${step}`).toBe(hex);
        expect(steps[Number(step) - 1]?.source, `${name} ${step}`).toBe(hex === seed.seed ? "seed" : "kept");
      }
      const generated = steps.filter((s) => s.source === "generated");
      expect(generated.length, name).toBe(STEPS - Object.keys(seed.keep).length);
    }
  });

  it("carries the operator's four colours as seeds", () => {
    const seedOf = (name: string) => scale(name, seeds.scales[name]!).find((s) => s.source === "seed")?.hex;
    expect(seedOf("spring")).toBe("#ccfc93");
    expect(seedOf("mint")).toBe("#68e4ad");
    expect(seedOf("lime")).toBe("#c5ef5d");
    expect(seedOf("coral")).toBe("#e66570");
  });

  it("refuses a scale that cannot be built, saying how to fix it", () => {
    const keep = { "1": "#f8fcf2", "12": "#0e1d17" };
    expect(() => scale("x", { about: "", keep: { "1": "#f8fcf2" } })).toThrow(/keeps its first and last step/);
    expect(() => scale("x", { about: "", keep: { ...keep, "13": "#000001" } })).toThrow(/not a step from 1 to 12/);
    expect(() => scale("x", { about: "", seed: "#ccfc93", keep })).toThrow(/seed #ccfc93 has to be one of its kept steps/);
    expect(() => scale("x", { about: "", keep: { ...keep, "6": "#fafffa" } })).toThrow(/is not darker than step/);
  });

  it("writes each scale as palette.<scale>.<step> and keeps the translucent layers as written", () => {
    const tree = paletteTokens(seeds) as { palette: Record<string, Record<string, { $value?: string }>> };
    for (const name of Object.keys(seeds.scales)) {
      for (let step = 1; step <= STEPS; step++) expect(tree.palette[name]?.[String(step)]?.$value, `${name} ${step}`).toMatch(/^#[0-9a-f]{6}$/);
    }
    for (const [name, t] of Object.entries(seeds.translucent)) expect(tree.palette.translucent?.[name]?.$value).toBe(t.value);
  });
});
