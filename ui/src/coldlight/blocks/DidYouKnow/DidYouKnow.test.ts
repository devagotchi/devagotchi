import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./DidYouKnow.svelte?raw";
import DidYouKnow from "./DidYouKnow.svelte";
import { meta } from "./DidYouKnow.variants.ts";

const words = { heading: "Did you know?", sourceLabel: "Source", nextLabel: "Another" };
const facts: [{ text: string; source: string }, { text: string; source: string }] = [
  { text: "Kanban began in Toyota's factories.", source: "https://en.wikipedia.org/wiki/Kanban" },
  { text: "SSH was written in 1995.", source: "https://en.wikipedia.org/wiki/Secure_Shell" },
];

describe("DidYouKnow", () => {
  it("shows one fact under its heading, with its source", () => {
    render(DidYouKnow, { ...words, facts });
    expect(screen.getByRole("heading", { name: words.heading })).toBeTruthy();
    expect(screen.getByText(facts[0].text).getAttribute("aria-live")).toBe("polite");
    expect(screen.getByRole("link", { name: words.sourceLabel }).getAttribute("href")).toBe(facts[0].source);
  });

  it("shows the next fact on press, and wraps around", async () => {
    render(DidYouKnow, { ...words, facts, start: 1 });
    expect(screen.getByText(facts[1].text)).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: words.nextLabel }));
    expect(screen.getByText(facts[0].text)).toBeTruthy();
  });

  it("offers no next button for one fact, and renders nothing for none", () => {
    const one = render(DidYouKnow, { ...words, facts: facts.slice(0, 1) });
    expect(screen.queryByRole("button")).toBeNull();
    one.unmount();
    render(DidYouKnow, { ...words, facts: [] });
    expect(screen.queryByRole("heading")).toBeNull();
  });

  it("styles every variant it declares", () => {
    expectVariantsStyled(meta, source);
  });
});
