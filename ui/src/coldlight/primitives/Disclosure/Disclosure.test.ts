import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { createRawSnippet } from "svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Disclosure.svelte?raw";
import Disclosure from "./Disclosure.svelte";
import { meta } from "./Disclosure.variants.ts";

const children = createRawSnippet(() => ({ render: () => "<p>claude took it</p>" }));

describe("Disclosure", () => {
  it("is closed until opened, its line saying what is inside and how much", () => {
    const { container } = render(Disclosure, { label: "What happened", detail: "3 events", children });
    const details = container.querySelector("details") as HTMLDetailsElement;
    expect(details.open).toBe(false);
    const line = container.querySelector("summary") as HTMLElement;
    expect(line.textContent?.replace(/\s+/g, " ").trim()).toBe("What happened 3 events");
  });

  it("opens and closes from its line", async () => {
    const { container } = render(Disclosure, { label: "What happened", children });
    const details = container.querySelector("details") as HTMLDetailsElement;
    await userEvent.click(screen.getByText("What happened"));
    expect(details.open).toBe(true);
    expect(screen.getByText("claude took it")).toBeTruthy();
    await userEvent.click(screen.getByText("What happened"));
    expect(details.open).toBe(false);
  });

  it("starts open when asked", () => {
    const { container } = render(Disclosure, { label: "What happened", open: true, children });
    expect((container.querySelector("details") as HTMLDetailsElement).open).toBe(true);
  });

  it("styles every variant it declares", () => expectVariantsStyled(meta, source));
});
