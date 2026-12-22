import { render, screen, within } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import frame from "../TimeChart/TimeChart.svelte?raw";
import source from "./LineChart.svelte?raw";
import LineChart from "./LineChart.svelte";
import { meta } from "./LineChart.variants.ts";

// The lines are drawn by LayerChart, which jsdom gives no size; they are looked at in Storybook.
const points = [
  { at: new Date(2026, 11, 1), values: { signups: 3 } },
  { at: new Date(2026, 11, 2), values: { signups: 5 } },
];
const words = { table: "Show the numbers", time: "Day" };

describe("LineChart", () => {
  it("is a chart over time in TimeChart's frame, named by its label, at its size", () => {
    render(LineChart, { label: "Sign-ups per day", series: [{ key: "signups", label: "Sign-ups" }], points, words, size: "tall" });
    const figure = screen.getByRole("figure", { name: "Sign-ups per day" });
    expect(figure.dataset.size).toBe("tall");
    expect(within(figure).getByRole("group", { name: "Sign-ups per day" })).toBeTruthy();
    expect(within(figure).getByText("Show the numbers")).toBeTruthy();
  });

  it("takes TimeChart's states", () => {
    render(LineChart, { label: "Sign-ups per day", series: [{ key: "signups", label: "Sign-ups" }], points: [], words: { ...words, empty: "No sign-ups yet." } });
    expect(screen.getByRole("figure").dataset.state).toBe("empty");
    expect(screen.getByText("No sign-ups yet.")).toBeTruthy();
  });

  // Its sizes are its frame's: TimeChart's CSS draws them.
  it("styles every variant it declares, and no other", () => expectVariantsStyled(meta, source + frame));
});
