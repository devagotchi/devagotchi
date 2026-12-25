import { createRawSnippet } from "svelte";
import { render, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Reveal.svelte?raw";
import Reveal from "./Reveal.svelte";
import { meta } from "./Reveal.variants.ts";

describe("Reveal", () => {
  it("keeps its content in the page from the start", () => {
    const children = createRawSnippet(() => ({ render: () => "<p>Machines</p>" }));
    render(Reveal, { children, step: 2 });
    expect(screen.getByText("Machines")).toBeTruthy();
  });

  it("styles every variant it declares", () => expectVariantsStyled(meta, source));
});
