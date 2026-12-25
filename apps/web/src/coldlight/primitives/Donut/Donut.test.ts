import { render, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Donut.svelte?raw";
import Donut from "./Donut.svelte";
import { meta } from "./Donut.variants.ts";

describe("Donut", () => {
  it("is named by its whole, with every part in words", () => {
    render(Donut, {
      label: "Customers by plan",
      total: "12",
      parts: [
        { label: "Free", value: 9, valueText: "9" },
        { label: "Pro", value: 3, valueText: "3" },
      ],
    });
    expect(screen.getByRole("img", { name: "Customers by plan: 12" })).toBeTruthy();
    expect(screen.getByText("Pro")).toBeTruthy();
  });

  it("styles every variant it declares", () => expectVariantsStyled(meta, source));
});
