import { render, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./ConnectionMap.svelte?raw";
import ConnectionMap from "./ConnectionMap.svelte";
import { meta } from "./ConnectionMap.variants.ts";

describe("ConnectionMap", () => {
  it("is a figure named by its label, with the map in words", () => {
    render(ConnectionMap, {
      label: "Your setup",
      summary: "You, Claude, the hub and dabo, online",
      person: { id: "you", title: "You", detail: "Signed in" },
      apps: [{ id: "claude", title: "Claude", detail: "Connected" }],
      hub: { id: "hub", title: "Devagotchi", detail: "app.devagotchi.com" },
      machines: [{ id: "dabo", title: "dabo", detail: "Online", live: true }],
    });
    expect(screen.getByRole("figure", { name: "Your setup" })).toBeTruthy();
    expect(screen.getByText("You, Claude, the hub and dabo, online")).toBeTruthy();
  });

  it("styles every variant it declares", () => expectVariantsStyled(meta, source));
});
