import { render, screen, within } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./StatTile.svelte?raw";
import StatTile from "./StatTile.svelte";
import { meta, readingOf } from "./StatTile.variants.ts";

const tile = () => screen.getByRole("group");

describe("StatTile", () => {
  it("is a group named by its label, read as the label, the figure and the change in words", () => {
    render(StatTile, { label: "Revenue this month", value: "$4,210", change: { direction: "down", text: "Down 3% on last month" } });
    const group = screen.getByRole("group", { name: "Revenue this month" });
    expect(group.textContent?.replace(/\s+/g, " ").trim()).toBe("Revenue this month $4,210 Down 3% on last month");
    expect(group.dataset.size).toBe(meta.variants.size.default);
    expect(group.dataset.state).toBe("ready");
  });

  it("counts a number up to it (at once under reduced motion)", () => {
    render(StatTile, { label: "Calls today", value: 1240 });
    expect(within(tile()).getByText("1,240")).toBeTruthy();
  });

  it("reads a change by whether up is wanted", () => {
    expect(readingOf("up", "good")).toBe("good");
    expect(readingOf("down", "good")).toBe("bad");
    expect(readingOf("up", "bad")).toBe("bad");
    expect(readingOf("down", "bad")).toBe("good");
    expect(readingOf("flat", "good")).toBe("neutral");
    expect(readingOf("up", "neutral")).toBe("neutral");
    expect(readingOf(undefined, "good")).toBe("neutral");
    render(StatTile, { label: "Failed calls", value: 9, upIs: "bad", change: { direction: "up", text: "Up 4 on yesterday" } });
    expect(tile().dataset.reading).toBe("bad");
  });

  it("draws its sparkline as one image named by its words, without repeating them under it", () => {
    render(StatTile, { label: "Sign-ups", value: 42, spark: { values: [1, 3, 2, 5], label: "Sign-ups per day", valueText: "5 today" } });
    expect(screen.getByRole("img", { name: "Sign-ups per day: 5 today" })).toBeTruthy();
    expect(tile().querySelector("figure")?.dataset.caption).toBe("hidden");
  });

  it("links the whole tile to the rows behind the figure, named by the link's words", () => {
    render(StatTile, { label: "Sign-ups", value: 42, href: "/customers", linkLabel: "See every sign-up" });
    const link = screen.getByRole("link", { name: "See every sign-up" });
    expect(link.getAttribute("href")).toBe("/customers");
    expect(tile().dataset.linked).toBe("true");
  });

  it("has no link without its words", () => {
    render(StatTile, { label: "Sign-ups", value: 42, href: "/customers" });
    expect(screen.queryByRole("link")).toBeNull();
  });

  it("while loading keeps its shape, is busy, says its message to screen readers and has no link", () => {
    render(StatTile, { label: "Sign-ups", state: "loading", message: "Reading sign-ups", href: "/x", linkLabel: "See all" });
    expect(tile().getAttribute("aria-busy")).toBe("true");
    expect(within(tile()).getByText("Reading sign-ups")).toBeTruthy();
    expect(tile().querySelectorAll(".bone").length).toBeGreaterThan(0);
    expect(screen.queryByRole("link")).toBeNull();
  });

  it("when empty or failed shows its message in place of the figure, with its action", () => {
    const action = createRawSnippet(() => ({ render: () => "<button>Try again</button>" }));
    render(StatTile, { label: "Revenue", value: "$1", state: "error", message: "The payment provider did not answer.", action });
    expect(within(tile()).queryByText("$1")).toBeNull();
    expect(within(tile()).getByText("The payment provider did not answer.")).toBeTruthy();
    expect(screen.getByRole("button", { name: "Try again" })).toBeTruthy();
  });

  it("styles every variant it declares, and no other", () => expectVariantsStyled(meta, source));
});
