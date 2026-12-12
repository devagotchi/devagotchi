import { render, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Visual.svelte?raw";
import Visual from "./Visual.svelte";
import { meta } from "./Visual.variants.ts";

describe("Visual", () => {
  it("is decoration without a label and an image with one", () => {
    const { container } = render(Visual, { kind: "hub" });
    expect(container.querySelector("svg")?.getAttribute("aria-hidden")).toBe("true");
    render(Visual, { kind: "machine", label: "Your laptop" });
    expect(screen.getByRole("img", { name: "Your laptop" })).toBeTruthy();
  });

  it("styles every variant it declares", () => expectVariantsStyled(meta, source));
});
