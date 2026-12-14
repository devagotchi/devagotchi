import { render, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Sparkline.svelte?raw";
import Sparkline from "./Sparkline.svelte";
import { meta } from "./Sparkline.variants.ts";

describe("Sparkline", () => {
  it("is one image named by its words", () => {
    render(Sparkline, { values: [1, 4, 2, 8], label: "Calls per hour", valueText: "8 in the last hour" });
    expect(screen.getByRole("img", { name: "Calls per hour: 8 in the last hour" })).toBeTruthy();
  });

  it("styles every variant it declares", () => expectVariantsStyled(meta, source));
});
