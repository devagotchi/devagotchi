import { render, screen, within } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Waterfall.svelte?raw";
import Waterfall from "./Waterfall.svelte";
import { formatMs, marks, meta, place, type WaterfallWords } from "./Waterfall.variants.ts";

const words: WaterfallWords = {
  step: "Step",
  start: "Started",
  took: "Took",
  whole: "Hatched: timed as a whole.",
  empty: "Nothing inside.",
  kinds: { request: "Request", tool: "Tool call", query: "Query", outside: "Outside call", hop: "Hop", span: "Step" },
};

describe("Waterfall", () => {
  it("is a table of steps, each named by its row header with its kind, start and time in words", () => {
    render(Waterfall, {
      label: "Request r-1",
      total: 40,
      words,
      steps: [
        { id: "0", name: "POST /mcp", start: 0, duration: 40, depth: 0, kind: "request" },
        { id: "1", name: "SELECT machines", start: 2, duration: 1.5, depth: 1, kind: "query" },
        { id: "2", name: "link", start: 5, duration: 30, depth: 1, kind: "hop", whole: true },
      ],
    });
    const table = screen.getByRole("table", { name: "Request r-1" });
    const rows = within(table).getAllByRole("row");
    expect(rows).toHaveLength(4);
    const query = within(table).getByRole("rowheader", { name: /SELECT machines/ });
    expect(query.textContent).toContain("Query");
    expect(within(rows[2] as HTMLElement).getByText("2.0 ms")).toBeTruthy();
    expect(within(rows[2] as HTMLElement).getByText("1.5 ms")).toBeTruthy();
    expect(screen.getByText(words.whole)).toBeTruthy();
  });

  it("says when there is nothing inside", () => {
    render(Waterfall, { label: "Request r-2", steps: [], words });
    expect(screen.getByText("Nothing inside.")).toBeTruthy();
    expect(screen.queryByRole("table")).toBeNull();
  });

  it("places every bar on the scale, never off its ends or too thin to see", () => {
    expect(place({ start: 10, duration: 20 }, 40)).toEqual({ left: 0.25, width: 0.5 });
    expect(place({ start: 39, duration: 20 }, 40).width).toBeCloseTo(0.025);
    expect(place({ start: 0, duration: 0 }, 40).width).toBeGreaterThan(0);
    expect(place({ start: 5, duration: 5 }, 0)).toEqual({ left: 0, width: 1 });
    expect(marks(40)).toEqual([0, 10, 20, 30, 40]);
    expect(formatMs(12.34)).toBe("12.3 ms");
    expect(formatMs(1240)).toBe("1.24 s");
  });

  it("styles every variant it declares", () => expectVariantsStyled(meta, source));
});
