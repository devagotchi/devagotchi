import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./KnowledgeDrop.svelte?raw";
import KnowledgeDrop from "./KnowledgeDrop.svelte";
import { meta } from "./KnowledgeDrop.variants.ts";

const drop = {
  title: "One owner at a time",
  text: "While an AI holds a ticket, nobody else can change that work.",
  refs: [{ label: "How the board works", href: "/docs" }],
  closeLabel: "Close",
};

describe("KnowledgeDrop", () => {
  it("opens its explanation, named by its title, with its references", async () => {
    render(KnowledgeDrop, drop);
    await userEvent.click(screen.getByRole("button", { name: drop.title }));
    const panel = screen.getByRole("dialog", { name: drop.title });
    expect(within(panel).getByText(drop.text)).toBeTruthy();
    const link = within(panel).getByRole("link", { name: "How the board works" });
    expect(link.getAttribute("href")).toBe("/docs");
    expect(link.getAttribute("rel")).toBe("noopener");
  });

  it("takes other words for its button, and shows no list without references", async () => {
    render(KnowledgeDrop, { ...drop, refs: [], label: "Why?" });
    await userEvent.click(screen.getByRole("button", { name: "Why?" }));
    const panel = screen.getByRole("dialog", { name: drop.title });
    expect(within(panel).queryByRole("list")).toBeNull();
  });

  it("styles every variant it declares", () => {
    expectVariantsStyled(meta, source);
  });
});
