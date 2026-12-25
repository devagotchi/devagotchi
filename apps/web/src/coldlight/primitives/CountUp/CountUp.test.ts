import { render } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./CountUp.svelte?raw";
import CountUp from "./CountUp.svelte";
import { meta } from "./CountUp.variants.ts";

describe("CountUp", () => {
  it("is plain text in its size", () => {
    const { container } = render(CountUp, { value: 12, suffix: "%" });
    const count = container.querySelector<HTMLElement>(".count");
    expect(count?.dataset.size).toBe(meta.variants.size.default);
  });

  it("styles every variant it declares", () => expectVariantsStyled(meta, source));
});
