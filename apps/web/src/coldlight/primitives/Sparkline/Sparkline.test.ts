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

  it("hides its words under the line when asked, and keeps them as the drawing's name", () => {
    const { container } = render(Sparkline, { values: [1, 4, 2, 8], label: "Sign-ups per day", valueText: "8 today", caption: "hidden" });
    expect(container.querySelector("figure")?.dataset.caption).toBe("hidden");
    expect(screen.getByRole("img", { name: "Sign-ups per day: 8 today" })).toBeTruthy();
  });

  it("styles every variant it declares", () => expectVariantsStyled(meta, source));
});
