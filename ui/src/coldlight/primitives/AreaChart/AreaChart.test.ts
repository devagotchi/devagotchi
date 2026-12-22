import { render, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import frame from "../TimeChart/TimeChart.svelte?raw";
import source from "./AreaChart.svelte?raw";
import AreaChart from "./AreaChart.svelte";
import { meta } from "./AreaChart.variants.ts";

// The areas are drawn by LayerChart, which jsdom gives no size; they are looked at in Storybook.
const points = [
  { at: new Date(2026, 11, 1), values: { search: 3, link: 1 } },
  { at: new Date(2026, 11, 2), values: { search: 5, link: 2 } },
];
const series = [
  { key: "search", label: "A search" },
  { key: "link", label: "A friend's link" },
];
const words = { table: "Show the numbers", time: "Day", legend: "Where they came from" };

describe("AreaChart", () => {
  it("overlaps its areas unless told to stack them, in TimeChart's frame", () => {
    const { container } = render(AreaChart, { label: "Sign-ups per day", series, points, words });
    expect((container.querySelector(".area-chart") as HTMLElement).dataset.layout).toBe("overlap");
    expect(screen.getByRole("figure", { name: "Sign-ups per day" }).dataset.size).toBe(meta.variants.size.default);
  });

  it("stacks its areas, each still read by its own value", () => {
    const { container } = render(AreaChart, { label: "Sign-ups per day", series, points, words, layout: "stack" });
    expect((container.querySelector(".area-chart") as HTMLElement).dataset.layout).toBe("stack");
    expect(screen.getByRole("list", { name: "Where they came from" })).toBeTruthy();
  });

  // Its layouts are its own CSS; its sizes are its frame's.
  it("styles every variant it declares, and no other", () => expectVariantsStyled(meta, source + frame));
});
