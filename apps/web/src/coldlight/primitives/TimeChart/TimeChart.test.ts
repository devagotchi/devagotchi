import { fireEvent, render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { createRawSnippet } from "svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./TimeChart.svelte?raw";
import TimeChart from "./TimeChart.svelte";
import { keptLabels, labelSide, meta, PLOT_SIDE, seriesColour, stepTo, textAnchor, type TimePoint } from "./TimeChart.variants.ts";

// jsdom lays nothing out, so LayerChart never measures a size and draws nothing: these tests are of
// the frame around the drawing (its name, legend, keyboard, words and table). The drawing is looked
// at in Storybook, at 390 and 1280 pixels, light and dark.

const points: TimePoint[] = [
  { at: new Date(2026, 11, 1), values: { visitors: 120, signups: 8 } },
  { at: new Date(2026, 11, 2), values: { visitors: 1400, signups: null } },
  { at: new Date(2026, 11, 3), values: { visitors: 90, signups: 12 } },
];

const series = [
  { key: "visitors", label: "Visitors" },
  { key: "signups", label: "Sign-ups" },
];

const words = { table: "Show the numbers", time: "Day", legend: "Lines", empty: "No visits yet.", loading: "Reading visits" };
const marks = createRawSnippet(() => ({ render: () => "<g></g>" }));
const formatTime = (at: Date) => `${at.getDate()} Dec`;
const formatValue = (value: number) => value.toLocaleString("en");
const base = { label: "Visitors and sign-ups per day", series, points, words, marks, formatTime, formatValue };

describe("TimeChart", () => {
  it("is a figure named by its label, its plot one keyboard stop described by its summary", () => {
    render(TimeChart, { ...base, summary: "Visitors peaked on the 2nd." });
    const figure = screen.getByRole("figure", { name: base.label });
    expect(figure.dataset.state).toBe("ready");
    expect(figure.dataset.size).toBe(meta.variants.size.default);
    const plot = within(figure).getByRole("group", { name: base.label });
    expect(plot.tabIndex).toBe(0);
    expect(document.getElementById(plot.getAttribute("aria-describedby") ?? "")?.textContent).toBe("Visitors peaked on the 2nd.");
    expect(plot.querySelector(".drawing")?.getAttribute("aria-hidden")).toBe("true");
  });

  it("steps through its points with the arrow keys, Home and End, and reads each out", async () => {
    render(TimeChart, base);
    const plot = screen.getByRole("group", { name: base.label });
    const said = () => plot.parentElement?.querySelector("[aria-live]")?.textContent;
    plot.focus();
    const user = userEvent.setup();
    await user.keyboard("{ArrowRight}");
    expect(said()).toBe("1 Dec: Visitors 120, Sign-ups 8");
    await user.keyboard("{ArrowRight}");
    expect(said()).toBe("2 Dec: Visitors 1,400, Sign-ups –");
    await user.keyboard("{End}");
    expect(said()).toBe("3 Dec: Visitors 90, Sign-ups 12");
    await user.keyboard("{Home}");
    expect(said()).toBe("1 Dec: Visitors 120, Sign-ups 8");
    await user.keyboard("{Escape}");
    expect(said()).toBe("");
    await user.keyboard("{ArrowLeft}");
    expect(said()).toBe("3 Dec: Visitors 90, Sign-ups 12");
    await fireEvent.blur(plot);
    expect(said()).toBe("");
  });

  it("steps the way time runs on the screen, right to left too", () => {
    expect(stepTo("ArrowRight", -1, 3, false)).toBe(0);
    expect(stepTo("ArrowRight", 2, 3, false)).toBe(2);
    expect(stepTo("ArrowLeft", -1, 3, false)).toBe(2);
    expect(stepTo("ArrowLeft", 1, 3, true)).toBe(2);
    expect(stepTo("ArrowRight", 1, 3, true)).toBe(0);
    expect(stepTo("End", 0, 3, true)).toBe(2);
    expect(stepTo("Tab", 0, 3, false)).toBeUndefined();
    expect(stepTo("Home", -1, 0, false)).toBeUndefined();
  });

  it("centres a time label on its tick while it fits in the chart, else stands it flush and inwards", () => {
    expect(labelSide({ x: 600, width: 50 }, 1200)).toBe("centre");
    // At an end, a label up to twice the side room wide still fits centred.
    expect(labelSide({ x: 0, width: 2 * PLOT_SIDE }, 1200)).toBe("centre");
    expect(labelSide({ x: 1200, width: 2 * PLOT_SIDE }, 1200)).toBe("centre");
    // A wider one, as a wide font draws it, would reach past the chart: it reaches inwards.
    expect(labelSide({ x: 0, width: 2 * PLOT_SIDE + 2 }, 1200)).toBe("left");
    expect(labelSide({ x: 1200, width: 2 * PLOT_SIDE + 2 }, 1200)).toBe("right");
    expect(labelSide({ x: 1190, width: 120 }, 1200)).toBe("right");
    // Before the plot has a width, every label is centred.
    expect(labelSide({ x: 0, width: 400 }, 0)).toBe("centre");
  });

  it("stands a label with SVG's text-anchor, which reads start and end from the right, right to left", () => {
    expect(textAnchor("centre", false)).toBe("middle");
    expect(textAnchor("left", false)).toBe("start");
    expect(textAnchor("right", false)).toBe("end");
    expect(textAnchor("left", true)).toBe("end");
    expect(textAnchor("right", true)).toBe("start");
    expect(textAnchor("centre", true)).toBe("middle");
  });

  it("leaves out a time label that would touch another, keeping the ends and then the newest", () => {
    // Five ticks 60 px apart, labels 40 px wide: every label has room.
    const roomy = [0, 60, 120, 180, 240].map((x) => ({ x, width: 40 }));
    expect(keptLabels(roomy, 240)).toEqual([true, true, true, true, true]);
    // Labels 70 px wide touch their neighbours: the ends stay, then the newest that fit between.
    const tight = [0, 60, 120, 180, 240].map((x) => ({ x, width: 70 }));
    expect(keptLabels(tight, 240)).toEqual([true, false, true, false, true]);
    // Labels 80 px wide, 100 px apart, would all fit centred, but the first and last reach past the
    // chart centred, so they stand flush and reach further in: their neighbours are left out.
    const flushed = [0, 100, 200, 300, 400].map((x) => ({ x, width: 80 }));
    expect(keptLabels(flushed, 400)).toEqual([true, false, true, false, true]);
    expect(keptLabels([], 400)).toEqual([]);
  });

  it("colours each series from the chart roles in turn", () => {
    expect([0, 1, 2, 3, 4].map(seriesColour)).toEqual([
      "var(--cl-color-chart-series-1)",
      "var(--cl-color-chart-series-2)",
      "var(--cl-color-chart-series-3)",
      "var(--cl-color-chart-series-4)",
      "var(--cl-color-chart-series-1)",
    ]);
  });

  it("hides and shows a series from its legend, never the last one shown", async () => {
    render(TimeChart, base);
    const legend = screen.getByRole("list", { name: "Lines" });
    const visitors = within(legend).getByRole("button", { name: "Visitors" });
    const signups = within(legend).getByRole("button", { name: "Sign-ups" });
    expect(visitors.getAttribute("aria-pressed")).toBe("true");
    const user = userEvent.setup();
    await user.click(signups);
    expect(signups.getAttribute("aria-pressed")).toBe("false");
    expect((visitors as HTMLButtonElement).disabled).toBe(true);
    const plot = screen.getByRole("group", { name: base.label });
    plot.focus();
    await user.keyboard("{ArrowRight}");
    expect(plot.parentElement?.querySelector("[aria-live]")?.textContent).toBe("1 Dec: Visitors 120");
    await user.click(signups);
    expect(signups.getAttribute("aria-pressed")).toBe("true");
  });

  it("has no legend for one series", () => {
    render(TimeChart, { ...base, series: [series[0] as (typeof series)[number]] });
    expect(screen.queryByRole("list", { name: "Lines" })).toBeNull();
  });

  it("keeps the same numbers one step away as a table, every series and every time", async () => {
    render(TimeChart, base);
    await userEvent.setup().click(screen.getByText("Show the numbers"));
    const table = screen.getByRole("table", { name: base.label });
    expect(within(table).getAllByRole("columnheader").map((th) => th.textContent)).toEqual(["Day", "Visitors", "Sign-ups"]);
    expect(within(table).getAllByRole("rowheader").map((th) => th.textContent?.trim())).toEqual(["1 Dec", "2 Dec", "3 Dec"]);
    const rows = within(table).getAllByRole("row").slice(1);
    expect(rows.map((tr) => within(tr).getAllByRole("cell").map((td) => td.textContent?.trim()))).toEqual([
      ["120", "8"],
      ["1,400", "–"],
      ["90", "12"],
    ]);
  });

  it("while loading keeps the plot's shape, busy, and says so", () => {
    render(TimeChart, { ...base, state: "loading" });
    const figure = screen.getByRole("figure", { name: base.label });
    expect(figure.dataset.state).toBe("loading");
    const status = within(figure).getByRole("status");
    expect(status.getAttribute("aria-busy")).toBe("true");
    expect(status.textContent?.trim()).toBe("Reading visits");
    expect(screen.queryByText("Show the numbers")).toBeNull();
  });

  it("with no points says what fills it, where the plot would be", () => {
    render(TimeChart, { ...base, points: [] });
    expect(screen.getByRole("figure", { name: base.label }).dataset.state).toBe("empty");
    expect(screen.getByText("No visits yet.")).toBeTruthy();
    expect(screen.queryByRole("group", { name: base.label })).toBeNull();
  });

  it("can hide its label from sight, still its name", () => {
    render(TimeChart, { ...base, labelHidden: true });
    const figure = screen.getByRole("figure", { name: base.label });
    expect(figure.querySelector("figcaption")?.classList.contains("unseen")).toBe(true);
  });

  it("styles every variant it declares, and no other", () => expectVariantsStyled(meta, source));
});
