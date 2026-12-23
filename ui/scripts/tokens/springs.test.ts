import { describe, expect, it } from "vitest";
import { linear, position, settles, springsTs } from "./springs.ts";

describe("springs as tokens", () => {
  it("starts at rest and arrives", () => {
    const spring = { visualDuration: 0.2, bounce: 0.2 };
    expect(position(spring, 0)).toBeCloseTo(0, 6);
    expect(position(spring, 2)).toBeCloseTo(1, 3);
  });

  it("never overshoots with no bounce, and overshoots with one", () => {
    const flat = { visualDuration: 0.12, bounce: 0 };
    const springy = { visualDuration: 0.12, bounce: 0.4 };
    const peak = (s: typeof flat) => Math.max(...Array.from({ length: 400 }, (_, i) => position(s, i / 1000)));
    expect(peak(flat)).toBeLessThanOrEqual(1);
    expect(peak(springy)).toBeGreaterThan(1.05);
  });

  it("settles later the longer it looks and the more it bounces", () => {
    expect(settles({ visualDuration: 0.4, bounce: 0 })).toBeGreaterThan(settles({ visualDuration: 0.12, bounce: 0 }));
    expect(settles({ visualDuration: 0.12, bounce: 0.4 })).toBeGreaterThan(settles({ visualDuration: 0.12, bounce: 0 }));
  });

  it("is a CSS linear() easing from 0 to 1 over the time it takes to settle", () => {
    const { easing, ms } = linear({ visualDuration: 0.12, bounce: 0.2 }, 10);
    const values = easing.replace(/^linear\(|\)$/g, "").split(", ").map(Number);
    expect(values).toHaveLength(11);
    expect(values[0]).toBe(0);
    expect(values.at(-1)).toBe(1);
    expect(ms).toBe(settles({ visualDuration: 0.12, bounce: 0.2 }));
  });

  it("writes Motion's options for TypeScript, one per role", () => {
    const ts = springsTs({ press: { visualDuration: 0.12, bounce: 0, about: "Sinking." } });
    expect(ts).toContain('"press": { type: "spring", visualDuration: 0.12, bounce: 0 }');
    expect(ts).toContain("export type SpringRole");
  });
});
