import { describe as group, expect, it } from "vitest";
import { collisions, describe, overlap, type Box, type Drawn, type LayoutProblems } from "./layout.ts";

const box = (left: number, top: number, right: number, bottom: number): Box => ({ left, top, right, bottom });

/** Something drawn, in a tree given as paths: `a/b` sits inside `a`. */
const drawn = (what: string, boxes: Box[], at: Partial<Drawn<string>> = {}): Drawn<string> => ({
  what,
  where: what,
  layer: "page",
  flow: what,
  element: what,
  boxes,
  ...at,
});
const holds = (outer: string, inner: string) => inner.startsWith(`${outer}/`);

const none: LayoutProblems = { width: 390, height: 844, pageWidth: 390, pastTheSides: [], collisions: [] };

group("overlap", () => {
  it("counts boxes that share more than a pixel across and down", () => {
    for (const [a, b, expected] of [
      [box(0, 0, 100, 20), box(50, 10, 150, 30), true],
      [box(0, 0, 100, 20), box(100, 0, 200, 20), false],
      [box(0, 0, 100, 20), box(99.5, 0, 200, 20), false],
      [box(0, 0, 100, 20), box(0, 19.5, 100, 40), false],
      [box(0, 0, 100, 20), box(0, 18, 100, 40), true],
      [box(0, 0, 100, 20), box(200, 0, 300, 20), false],
    ] as const) {
      expect(overlap(a, b), JSON.stringify({ a, b })).toBe(expected);
    }
  });
});

group("collisions", () => {
  it("finds two runs of words drawn over each other in one layer", () => {
    const title = drawn("title", [box(130, 380, 230, 400)]);
    const label = drawn("label", [box(150, 385, 260, 405)]);
    expect(collisions([title, label], holds)).toEqual([[title, label]]);
  });

  it("finds a field drawn over a line of words", () => {
    const words = drawn("words", [box(0, 0, 200, 20), box(0, 24, 180, 44)]);
    const field = drawn("field", [box(150, 30, 300, 60)]);
    expect(collisions([words, field], holds)).toEqual([[words, field]]);
  });

  it("compares line by line: a field beside a short last line is clear, though the lines' outer box covers it", () => {
    const words = drawn("words", [box(0, 0, 200, 20), box(0, 24, 100, 44)]);
    const field = drawn("field", [box(150, 24, 300, 44)]);
    expect(collisions([words, field], holds)).toEqual([]);
  });

  it("leaves things in different layers alone: a menu covers the page on purpose", () => {
    const page = drawn("page text", [box(0, 0, 200, 20)]);
    const menu = drawn("menu item", [box(0, 0, 200, 20)], { layer: "menu" });
    expect(collisions([page, menu], holds)).toEqual([]);
  });

  it("leaves the lines of one block alone: tight type may touch by its leading", () => {
    const first = drawn("Welcome back,", [box(0, 0, 300, 40)], { flow: "h1" });
    const second = drawn("Jesse", [box(0, 38, 120, 78)], { flow: "h1" });
    expect(collisions([first, second], holds)).toEqual([]);
  });

  it("leaves a control and its own words alone", () => {
    const button = drawn("button", [box(0, 0, 120, 48)]);
    const label = drawn("button/label", [box(16, 14, 104, 34)]);
    expect(collisions([button, label], holds)).toEqual([]);
  });

  it("finds nothing among things that sit side by side", () => {
    const row = [0, 1, 2, 3].map((n) => drawn(`cell ${n}`, [box(n * 100, 0, n * 100 + 100, 20)]));
    expect(collisions(row, holds)).toEqual([]);
  });
});

group("describe", () => {
  it("says nothing when the layout holds", () => {
    expect(describe(none)).toBeUndefined();
  });

  it("names the page's width when it scrolls sideways, and what reaches past the side", () => {
    const text = describe({ ...none, pageWidth: 512, pastTheSides: [{ where: "li.ask > form.act", left: 200, right: 512 }] });
    expect(text).toContain("It scrolls sideways: the page is 512 px wide in a 390 px viewport.");
    expect(text).toContain("Past the side: li.ask > form.act spans 200 px to 512 px.");
  });

  it("names both of each pair drawn over each other, and counts past the first eight", () => {
    const pairs = Array.from({ length: 10 }, (_, n): [Drawn, Drawn] => [drawn(`"a${n}"`, []), drawn(`"b${n}"`, [])]);
    const text = describe({ ...none, collisions: pairs }) ?? "";
    expect(text).toContain('Drawn over each other: "a0" ("a0") and "b0" ("b0").');
    expect(text).not.toContain('"a8"');
    expect(text).toContain("… and 2 more drawn over each other.");
  });
});
