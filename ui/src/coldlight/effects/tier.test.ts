import { describe, expect, it } from "vitest";
import { tiers } from "../tokens/build/recipes.ts";
import { applyTier, defaultTier, device, isTier, TIER_ATTRIBUTE } from "./tier.ts";

describe("the effects tier", () => {
  it("is light when the browser asks to save data or has less than 4 GB, and standard otherwise", () => {
    expect(defaultTier({ saveData: true, memory: 8 })).toBe("lite");
    expect(defaultTier({ memory: 2 })).toBe("lite");
    expect(defaultTier({ memory: 4 })).toBe("standard");
    expect(defaultTier({})).toBe("standard");
  });

  it("reads the device from the browser, and takes a browser that says nothing as able", () => {
    expect(device({ connection: { saveData: true }, deviceMemory: 2 } as unknown as Navigator)).toEqual({ saveData: true, memory: 2 });
    expect(defaultTier(device(undefined))).toBe("standard");
  });

  it("puts the person's choice on the page, or the default, and leaves standard unwritten", () => {
    const root = document.createElement("html");
    expect(applyTier(root, "full", { memory: 2 })).toBe("full");
    expect(root.getAttribute(TIER_ATTRIBUTE)).toBe("full");
    expect(applyTier(root, "nonsense", { saveData: true })).toBe("lite");
    expect(root.getAttribute(TIER_ATTRIBUTE)).toBe("lite");
    expect(applyTier(root, undefined, {})).toBe("standard");
    expect(root.hasAttribute(TIER_ATTRIBUTE)).toBe(false);
  });

  it("knows the three tiers the tokens define, each with its budget", () => {
    expect(tiers.map((t) => t.name)).toEqual(["lite", "standard", "full"]);
    expect(isTier("lite") && isTier("full") && !isTier("heavy")).toBe(true);
    for (const tier of tiers) expect(tier.blurred).toBeLessThanOrEqual(4);
  });
});
