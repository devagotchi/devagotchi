import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Term.svelte?raw";
import Term from "./Term.svelte";
import { meta } from "./Term.variants.ts";

const words = { word: "broker", text: "The small program on each machine that runs what your AI asks." };

describe("Term", () => {
  it("is a word a keyboard reaches, described by its meaning", () => {
    render(Term, words);
    const word = screen.getByRole("button", { name: words.word });
    const tip = document.getElementById(word.getAttribute("aria-describedby") ?? "");
    expect(tip?.textContent).toBe(words.text);
    expect(word.getAttribute("type")).toBe("button");
  });

  it("shows its meaning on focus and hides it on Escape", async () => {
    render(Term, words);
    const word = screen.getByRole("button", { name: words.word });
    const tip = screen.getByRole("tooltip", { hidden: true });
    expect(tip.hidden).toBe(true);
    await userEvent.tab();
    expect(document.activeElement).toBe(word);
    expect(tip.hidden).toBe(false);
    await userEvent.keyboard("{Escape}");
    expect(tip.hidden).toBe(true);
  });

  it("styles every variant it declares", () => {
    expectVariantsStyled(meta, source);
  });
});
