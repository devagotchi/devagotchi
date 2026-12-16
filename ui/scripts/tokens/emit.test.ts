import { describe, expect, it } from "vitest";
import type { BuiltToken } from "./build.ts";
import { css, modeProblems, ts, valueOf } from "./emit.ts";

const token = (name: string, type: string, value: string, dark?: string): BuiltToken => ({
  name,
  css: `--cl-${name.replaceAll(".", "-")}`,
  layer: "semantic",
  type,
  description: "",
  value,
  ...(dark === undefined ? {} : { dark }),
});

const text = token("color.text", "color", "#11211a", "#ecf4e2");
const space = token("space.s", "dimension", "1rem");
const fast = token("duration.fast", "duration", "120ms");

describe("the token CSS", () => {
  it("writes a colour once, as light-dark() when the modes differ, and anything else as it is", () => {
    expect(valueOf(text)).toBe("light-dark(#11211a, #ecf4e2)");
    expect(valueOf(space)).toBe("1rem");
    const out = css([text, space, fast]);
    expect(out.match(/--cl-color-text:/g)).toHaveLength(1);
    expect(out).toContain("--cl-color-text: light-dark(#11211a, #ecf4e2);");
  });

  it("follows the system on :root and lets data-mode set the mode on any element inside", () => {
    const out = css([text]);
    expect(out).toMatch(/:root \{\n\s+color-scheme: light dark;/);
    expect(out).toContain('[data-mode="light"] {\n    color-scheme: light;');
    expect(out).toContain('[data-mode="dark"] {\n    color-scheme: dark;');
    // No scope sets a colour of its own: the mode is chosen, never overridden.
    expect(out).not.toMatch(/\[data-mode="dark"\] \{[^}]*--cl-/);
  });

  it("stills every duration under reduced motion, and is all in the tokens layer", () => {
    const out = css([text, fast]);
    expect(out).toMatch(/@media \(prefers-reduced-motion: reduce\) \{\n\s+:root \{\n\s+--cl-duration-fast: 0ms;/);
    expect(out.trimStart().split("\n")[1]).toBe("@layer tokens {");
  });

  it("refuses anything but a colour that differs between modes, saying how to fix it", () => {
    expect(modeProblems([text, space])).toEqual([]);
    const [problem] = modeProblems([token("elevation.lift", "shadow", "0 1px red", "0 1px blue")]);
    expect(problem).toContain("elevation.lift (shadow) differs between light and dark");
  });

  it("maps each token's name to the CSS that reads it, for TypeScript", () => {
    expect(ts([text])).toContain('"color.text": "var(--cl-color-text)",');
  });
});
