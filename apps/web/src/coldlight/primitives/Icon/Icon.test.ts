import { ArrowRight } from "@lucide/svelte";
import { render, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import Icon from "./Icon.svelte";

describe("Icon", () => {
  it("is hidden from screen readers beside words that say the same", () => {
    const { container } = render(Icon, { of: ArrowRight });
    const icon = container.querySelector(".icon");
    expect(icon?.getAttribute("aria-hidden")).toBe("true");
    expect(icon?.querySelector("svg")).toBeTruthy();
    expect(screen.queryByRole("img")).toBeNull();
  });

  it("is an image named by its label when it stands for words", () => {
    render(Icon, { of: ArrowRight, label: "Next" });
    expect(screen.getByRole("img", { name: "Next" })).toBeTruthy();
  });

  it("draws in the colour of the text around it", () => {
    const { container } = render(Icon, { of: ArrowRight });
    expect(container.querySelector("svg")?.getAttribute("stroke")).toBe("currentColor");
  });
});
