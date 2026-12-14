import { render, screen, within } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./BarChart.svelte?raw";
import BarChart from "./BarChart.svelte";
import { meta } from "./BarChart.variants.ts";

describe("BarChart", () => {
  it("is a list of amounts in words", () => {
    render(BarChart, {
      label: "Calls by tool",
      bars: [
        { label: "read_file", value: 640, valueText: "640 calls" },
        { label: "run", value: 320, valueText: "320 calls" },
      ],
    });
    const list = screen.getByRole("list", { name: "Calls by tool" });
    expect(within(list).getAllByRole("listitem")).toHaveLength(2);
    expect(within(list).getByText("640 calls")).toBeTruthy();
  });

  it("styles every variant it declares", () => expectVariantsStyled(meta, source));
});
