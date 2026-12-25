import { render, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Pulse.svelte?raw";
import Pulse from "./Pulse.svelte";
import { meta } from "./Pulse.variants.ts";

describe("Pulse", () => {
  it("says what is live in words", () => {
    render(Pulse, { label: "Online" });
    expect(screen.getByText("Online")).toBeTruthy();
  });

  it("styles every variant it declares", () => expectVariantsStyled(meta, source));
});
