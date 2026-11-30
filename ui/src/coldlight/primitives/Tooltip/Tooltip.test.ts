import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { createRawSnippet } from "svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Tooltip.svelte?raw";
import Tooltip from "./Tooltip.svelte";
import { meta } from "./Tooltip.variants.ts";

const text = "Run commands and builds on the machines you connected.";

const control = createRawSnippet((hint: () => { "aria-describedby": string }) => ({
  render: () => `<button type="button" aria-describedby="${hint()["aria-describedby"]}">Run programs</button>`,
}));

function setup() {
  render(Tooltip, { text, children: control });
  const button = screen.getByRole("button", { name: "Run programs" });
  const tip = screen.getByRole("tooltip", { hidden: true });
  return { button, tip };
}

describe("Tooltip", () => {
  it("describes its control, whether or not it is showing", () => {
    const { button, tip } = setup();
    expect(button.getAttribute("aria-describedby")).toBe(tip.id);
    expect(tip.textContent?.trim()).toBe(text);
    expect(tip.hidden).toBe(true);
  });

  it("shows while the pointer is over the control, and hides when it leaves", async () => {
    const { button, tip } = setup();
    await userEvent.hover(button);
    expect(tip.hidden).toBe(false);
    await userEvent.unhover(button);
    expect(tip.hidden).toBe(true);
  });

  it("shows on keyboard focus, and hides when focus moves on", async () => {
    const { button, tip } = setup();
    await userEvent.tab();
    expect(document.activeElement).toBe(button);
    expect(tip.hidden).toBe(false);
    await userEvent.tab();
    expect(tip.hidden).toBe(true);
  });

  it("hides on Escape without moving focus, and shows again on the next focus", async () => {
    const { button, tip } = setup();
    await userEvent.tab();
    await userEvent.keyboard("{Escape}");
    expect(tip.hidden).toBe(true);
    expect(document.activeElement).toBe(button);
    await userEvent.tab();
    await userEvent.tab({ shift: true });
    expect(tip.hidden).toBe(false);
  });

  it("uses the default placement", () => {
    setup();
    expect(screen.getByRole("tooltip", { hidden: true }).parentElement?.dataset.placement).toBe(
      meta.variants.placement.default,
    );
  });

  it("styles every variant it declares, and no other", () => {
    expectVariantsStyled(meta, source);
  });
});
