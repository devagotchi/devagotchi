import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { createRawSnippet } from "svelte";
import { afterEach, describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Popover.svelte?raw";
import Popover from "./Popover.svelte";
import { meta } from "./Popover.variants.ts";

const words = { label: "What it can never do", title: "Whatever its switches say", closeLabel: "Close" };
const body = createRawSnippet(() => ({ render: () => `<ul><li>It never sees your password.</li></ul>` }));

function setup() {
  const outside = document.createElement("button");
  outside.textContent = "Elsewhere";
  outside.dataset.outside = "";
  document.body.append(outside);
  render(Popover, { ...words, children: body });
  const button = screen.getByRole("button", { name: words.label });
  const panel = screen.getByRole("dialog", { hidden: true });
  return { button, panel, outside };
}

afterEach(() => {
  for (const element of document.querySelectorAll("[data-outside]")) element.remove();
});

describe("Popover", () => {
  it("is a button that says it is closed and which panel it opens", () => {
    const { button, panel } = setup();
    expect(button.getAttribute("aria-expanded")).toBe("false");
    expect(button.getAttribute("aria-controls")).toBe(panel.id);
    expect(panel.hidden).toBe(true);
    expect(button.closest("[data-align]")?.getAttribute("data-align")).toBe(meta.variants.align.default);
    expect(button.closest("[data-side]")?.getAttribute("data-side")).toBe("below");
  });

  it("opens on press, named by its title, with focus moved into it", async () => {
    const { button } = setup();
    await userEvent.click(button);
    expect(button.getAttribute("aria-expanded")).toBe("true");
    const panel = screen.getByRole("dialog", { name: words.title });
    expect(panel.hidden).toBe(false);
    expect(document.activeElement).toBe(panel);
    expect(within(panel).getByText("It never sees your password.")).toBeTruthy();
  });

  it("closes on Escape and puts focus back on the button", async () => {
    const { button, panel } = setup();
    await userEvent.click(button);
    await userEvent.keyboard("{Escape}");
    expect(panel.hidden).toBe(true);
    expect(button.getAttribute("aria-expanded")).toBe("false");
    expect(document.activeElement).toBe(button);
  });

  it("closes from its close button, and from its button pressed again", async () => {
    const { button, panel } = setup();
    await userEvent.click(button);
    await userEvent.click(within(panel).getByRole("button", { name: words.closeLabel }));
    expect(panel.hidden).toBe(true);
    expect(document.activeElement).toBe(button);
    await userEvent.click(button);
    await userEvent.click(button);
    expect(panel.hidden).toBe(true);
  });

  it("closes on a press outside it, leaving focus where the press put it", async () => {
    const { button, panel, outside } = setup();
    await userEvent.click(button);
    await userEvent.click(outside);
    expect(panel.hidden).toBe(true);
    expect(document.activeElement).toBe(outside);
  });

  it("styles every variant it declares, and no other", () => {
    expectVariantsStyled(meta, source);
  });
});
