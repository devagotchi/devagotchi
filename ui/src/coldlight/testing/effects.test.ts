import { describe, expect, it } from "vitest";
import { tiers } from "../tokens/build/recipes.ts";
import { countEffects, effectsProblems, type Drawn } from "./effects.ts";

const none: Drawn = { tier: "standard", blurred: [], filtered: [], loops: [], blurredInRows: [], bareGlass: [] };
const standard = tiers.find((t) => t.name === "standard");

describe("the effects check", () => {
  it("passes what stays within the tier's budget", () => {
    expect(effectsProblems({ ...none, blurred: ["header", "nav.bar"] })).toEqual([]);
  });

  it("names what goes over the tier's budget, and the tier", () => {
    const blurred = Array.from({ length: (standard?.blurred ?? 0) + 1 }, (_, i) => `div.pane${i}`);
    expect(effectsProblems({ ...none, blurred })[0]).toMatch(/blurred layers .* the standard tier allows 4/);
    expect(effectsProblems({ ...none, tier: "lite", blurred: ["header"] })[0]).toMatch(/the lite tier allows 0/);
    expect(effectsProblems({ ...none, filtered: ["svg"] })[0]).toMatch(/SVG-filtered elements .* allows 0/);
    expect(effectsProblems({ ...none, tier: "full", filtered: ["svg"] })).toEqual([]);
  });

  it("refuses glass in a list's rows and a glass family with no backdrop", () => {
    expect(effectsProblems({ ...none, blurredInRows: ["li.row"] })[0]).toMatch(/never what scrolls/);
    expect(effectsProblems({ ...none, bareGlass: ["section[glass]"] })[0]).toMatch(/give the section a data-backdrop/);
  });

  it("finds a glass family with no backdrop under it on a page", () => {
    document.body.innerHTML = '<section data-family="glass"></section><div data-backdrop="grid"><section data-family="glass"></section></div>';
    expect(countEffects(window).bareGlass).toEqual(["section[glass]"]);
    document.body.innerHTML = "";
  });
});
