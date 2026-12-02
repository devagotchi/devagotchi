import { render, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Meter.svelte?raw";
import Meter from "./Meter.svelte";
import { meta } from "./Meter.variants.ts";

const ratioOf = (meter: HTMLElement) => meter.querySelector<HTMLElement>(".fill")?.style.getPropertyValue("--ratio");

describe("Meter", () => {
  it("is a meter named by its label, reading out its words", () => {
    render(Meter, { label: "read_file", value: 3000, max: 4000, valueText: "3,000 tokens" });
    const meter = screen.getByRole("meter", { name: "read_file" });
    expect(meter.getAttribute("aria-valuenow")).toBe("3000");
    expect(meter.getAttribute("aria-valuemax")).toBe("4000");
    expect(meter.getAttribute("aria-valuetext")).toBe("3,000 tokens");
    expect(screen.getByText("3,000 tokens")).toBeTruthy();
    expect(ratioOf(meter)).toBe("0.75");
    expect(meter.closest<HTMLElement>(".meter")?.dataset.tone).toBe(meta.variants.tone.default);
  });

  it("draws none of a whole of nothing and never more than all", () => {
    render(Meter, { label: "Empty", value: 5, max: 0, valueText: "5" });
    expect(ratioOf(screen.getByRole("meter", { name: "Empty" }))).toBe("0");
    render(Meter, { label: "Over", value: 9, max: 3, valueText: "9 of 3" });
    const over = screen.getByRole("meter", { name: "Over" });
    expect(ratioOf(over)).toBe("1");
    expect(over.getAttribute("aria-valuenow")).toBe("3");
  });

  it("carries the tone it is given and takes no focus", () => {
    render(Meter, { label: "Budget", value: 1, max: 2, valueText: "half", tone: "warning" });
    const meter = screen.getByRole("meter", { name: "Budget" });
    expect(meter.closest<HTMLElement>(".meter")?.dataset.tone).toBe("warning");
    expect(meter.hasAttribute("tabindex")).toBe(false);
  });

  it("styles every variant it declares, and no other", () => {
    expectVariantsStyled(meta, source);
  });
});
