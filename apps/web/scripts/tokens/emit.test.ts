import { describe, expect, it } from "vitest";
import type { BuiltToken } from "./build.ts";
import { css, fontFace, modeProblems, ts, typeSets, valueOf } from "./emit.ts";

const token = (name: string, type: string, value: string, dark?: string): BuiltToken => ({
  name,
  css: `--cl-${name.replaceAll(".", "-")}`,
  layer: "semantic",
  type,
  description: "",
  value,
  ...(dark === undefined ? {} : { dark }),
});

const text = token("color.fg.default", "color", "#11211a", "#ecf4e2");
const space = token("space.s", "dimension", "1rem");
const fast = token("duration.fast", "duration", "120ms");

describe("the token CSS", () => {
  it("writes a colour once, as light-dark() when the modes differ, and anything else as it is", () => {
    expect(valueOf(text)).toBe("light-dark(#11211a, #ecf4e2)");
    expect(valueOf(space)).toBe("1rem");
    const out = css([text, space, fast]);
    expect(out.match(/--cl-color-fg-default:/g)).toHaveLength(1);
    expect(out).toContain("--cl-color-fg-default: light-dark(#11211a, #ecf4e2);");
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

  it("writes each type set whole under data-font, and its font files before the tokens", () => {
    const ui = (family: string) => token("font.ui", "fontFamily", family);
    const label = (family: string) => token("type.label", "typography", `550 1rem/1.2 ${family}`);
    const out = css([text, ui("system-ui"), label("system-ui")], {
      fonts: { system: [ui("system-ui"), label("system-ui")], inter: [ui("'Inter Variable'"), label("'Inter Variable'")] },
      faces: [{ family: "Inter Variable", file: "fonts/InterVariable.woff2", style: "normal", weight: "100 900" }],
    });
    expect(out).toContain('[data-font="system"] {\n    --cl-font-ui: system-ui;\n    --cl-type-label: 550 1rem/1.2 system-ui;');
    expect(out).toContain(`[data-font="inter"] {\n    --cl-font-ui: 'Inter Variable';\n    --cl-type-label: 550 1rem/1.2 'Inter Variable';`);
    expect(out.indexOf("@font-face")).toBeLessThan(out.indexOf("@layer tokens"));
  });

  it("names a font file's family, place, style and weights, and swaps it in when it arrives", () => {
    const face = fontFace({ family: "Inter Variable", file: "../fonts/InterVariable-Italic.woff2", style: "italic", weight: "100 900" });
    expect(face).toContain('font-family: "Inter Variable";');
    expect(face).toContain('src: url("../fonts/InterVariable-Italic.woff2") format("woff2");');
    expect(face).toContain("font-style: italic;");
    expect(face).toContain("font-weight: 100 900;");
    expect(face).toContain("font-display: swap;");
  });

  it("imports each font package's stylesheet first, as CSS requires, before any face or token", () => {
    const out = css([text], { fonts: {}, faces: [], imports: ["@fontsource-variable/lexend/wght.css"] });
    const lines = out.split("\n");
    expect(lines[1]).toBe('@import "@fontsource-variable/lexend/wght.css";');
    expect(out.indexOf("@import")).toBeLessThan(out.indexOf("@layer tokens"));
  });

  it("lists every type set for a picker, the default first, with its name typed", () => {
    const out = typeSets([
      { name: "system", label: "System", about: "Each computer's own." },
      { name: "lexend", label: "Lexend", about: "Easier reading." },
    ]);
    expect(out).toContain('"name": "system"');
    expect(out.indexOf('"system"')).toBeLessThan(out.indexOf('"lexend"'));
    expect(out).toContain('export type TypeSetName = (typeof typeSets)[number]["name"];');
  });

  it("maps each token's name to the CSS that reads it, for TypeScript", () => {
    expect(ts([text])).toContain('"color.fg.default": "var(--cl-color-fg-default)",');
  });
});
