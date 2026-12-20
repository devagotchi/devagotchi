import { Check } from "@lucide/svelte";
import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { createRawSnippet } from "svelte";
import { describe, expect, it, vi } from "vitest";
import { variants } from "../../tokens/build/variants.ts";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Button.svelte?raw";
import Button from "./Button.svelte";
import { meta } from "./Button.variants.ts";

const label = (text: string) => createRawSnippet(() => ({ render: () => `<span>${text}</span>` }));

describe("Button", () => {
  it("is a button labelled by its text, with the default variants", () => {
    render(Button, { children: label("Save") });
    const button = screen.getByRole("button", { name: "Save" });
    expect(button.getAttribute("type")).toBe("button");
    expect(button.dataset.tone).toBe(meta.variants.tone.default);
    expect(button.dataset.emphasis).toBe(meta.variants.emphasis.default);
  });

  it("does its action when pressed, by pointer or keyboard", async () => {
    const onclick = vi.fn();
    render(Button, { children: label("Approve"), onclick });
    const button = screen.getByRole("button", { name: "Approve" });
    await userEvent.click(button);
    button.focus();
    await userEvent.keyboard("{Enter}");
    expect(onclick).toHaveBeenCalledTimes(2);
  });

  it("is disabled and says so while busy", async () => {
    const onclick = vi.fn();
    render(Button, { children: label("Deploy"), busy: true, onclick });
    const button = screen.getByRole("button", { name: "Deploy" });
    expect(button.hasAttribute("disabled")).toBe(true);
    expect(button.getAttribute("aria-busy")).toBe("true");
    await userEvent.click(button);
    expect(onclick).not.toHaveBeenCalled();
  });

  it("answers as what it is when no interaction is given, and as told when one is", () => {
    const kinds = [
      [{}, "tap"],
      [{ tone: "accent", emphasis: "solid" }, "commit"],
      [{ tone: "danger" }, "caution"],
      [{ pressed: false }, "toggle"],
      [{ interaction: "go" }, "go"],
    ] as const;
    for (const [props, kind] of kinds) {
      const { unmount } = render(Button, { children: label("Do it"), ...props });
      expect(screen.getByRole("button", { name: "Do it" }).dataset.interaction).toBe(kind);
      unmount();
    }
  });

  it("is a toggle that says whether it is on", async () => {
    render(Button, { children: label("Notifications"), pressed: true });
    expect(screen.getByRole("button", { name: "Notifications", pressed: true })).toBeTruthy();
  });

  it("keeps its icon from screen readers, and its words apart from the surface that sinks and gives", () => {
    render(Button, { children: label("Save"), icon: Check, iconAt: "end" });
    const button = screen.getByRole("button", { name: "Save" });
    expect(button.querySelector('.icon[data-at="end"] [aria-hidden="true"] svg')).toBeTruthy();
    const surface = button.querySelector('[data-layer="surface"]');
    expect(surface?.getAttribute("aria-hidden")).toBe("true");
    expect(surface?.querySelector('[data-layer="wave"]')).toBeTruthy();
    expect(surface?.textContent).toBe("");
    expect(button.querySelector('[data-layer="content"] .label')?.textContent).toBe("Save");
  });

  it("wears its variant's colours from the token data, and a toggle's on state when on", async () => {
    render(Button, { props: { children: label("Save"), tone: "accent", emphasis: "solid" } });
    expect(screen.getByRole("button", { name: "Save" }).dataset.clButton).toBe("accent-solid");
    render(Button, { props: { children: label("Pin"), pressed: true } });
    expect(screen.getByRole("button", { name: "Pin" }).dataset.clButtonState).toBe("on");
  });

  it("is solid whenever it is the brand: its gradient is the brand moment", () => {
    render(Button, { props: { children: label("Get started"), tone: "brand", emphasis: "quiet" } });
    const button = screen.getByRole("button", { name: "Get started" });
    expect(button.dataset.clButton).toBe("brand-solid");
    expect(button.dataset.interaction).toBe("commit");
  });

  it("has colours as data for every tone and emphasis it offers, and none beside", () => {
    const offered = Object.keys(meta.variants.tone.values).flatMap((tone) =>
      tone === "brand" ? ["brand-solid"] : Object.keys(meta.variants.emphasis.values).map((emphasis) => `${tone}-${emphasis}`),
    );
    expect([...variants.button].sort()).toEqual(offered.sort());
  });

  it("styles every variant it declares, and no other", () => {
    expectVariantsStyled(meta, source, { axes: ["tone", "emphasis"], variants: variants.button });
  });
});
