import { render, screen, within } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./LinkPreview.svelte?raw";
import LinkPreview from "./LinkPreview.svelte";
import { crumbs, hostOf, meta } from "./LinkPreview.variants.ts";

const page = { title: "About · Acme", url: "https://acme.example/about/team", description: "Who we are." };

describe("LinkPreview", () => {
  it("is a figure named by its label that shows a search result by default, its address as crumbs, and no link", () => {
    const { container } = render(LinkPreview, { label: "In search", site: "Acme", ...page });
    const figure = screen.getByRole("figure", { name: "In search" });
    expect(figure.dataset.look).toBe(meta.variants.look.default);
    expect(within(figure).getByText("acme.example › about › team")).toBeTruthy();
    expect(within(figure).getByText("About · Acme")).toBeTruthy();
    expect(within(figure).getByText("Who we are.")).toBeTruthy();
    expect(within(figure).getByText("Acme")).toBeTruthy();
    expect(container.querySelector("a")).toBeNull();
    expect(container.querySelector("img")).toBeNull();
  });

  it("shows a card with its picture across the top, decorative, and its host", () => {
    const { container } = render(LinkPreview, { label: "Shared", look: "card", image: "/assets/preview.png", ...page });
    const figure = screen.getByRole("figure", { name: "Shared" });
    expect(figure.dataset.look).toBe("card");
    const picture = container.querySelector("img");
    expect(picture?.getAttribute("src")).toBe("/assets/preview.png");
    expect(picture?.getAttribute("alt")).toBe("");
    expect(within(figure).getByText("acme.example")).toBeTruthy();
  });

  it("shows a plain band for a card with no picture", () => {
    const { container } = render(LinkPreview, { label: "Shared", look: "card", ...page });
    expect(container.querySelector(".picture")).toBeTruthy();
    expect(container.querySelector("img")).toBeNull();
  });

  it("writes an address as a search engine does, and keeps one it cannot read", () => {
    expect(crumbs("https://acme.example/")).toBe("acme.example");
    expect(crumbs("not an address")).toBe("not an address");
    expect(hostOf("https://acme.example:8443/x")).toBe("acme.example:8443");
  });

  it("styles every variant it declares, and no other", () => {
    expectVariantsStyled(meta, source);
  });
});
