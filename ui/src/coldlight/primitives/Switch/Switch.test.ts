import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { variants } from "../../tokens/build/variants.ts";
import switchTokens from "../../tokens/component/switch.tokens.json";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Switch.svelte?raw";
import Switch from "./Switch.svelte";
import { meta } from "./Switch.variants.ts";

describe("Switch", () => {
  it("is a switch named by its words, off until told otherwise", () => {
    render(Switch, { label: "Notifications on this phone" });
    const control = screen.getByRole("switch", { name: "Notifications on this phone" });
    expect(control.getAttribute("aria-checked")).toBe("false");
    expect(control.getAttribute("type")).toBe("button");
    expect(control.dataset.position).toBe(meta.variants.position.default);
  });

  it("flips by pointer and by keyboard, and says each new position", async () => {
    const onchange = vi.fn();
    render(Switch, { label: "Dev stats", onchange });
    const control = screen.getByRole("switch", { name: "Dev stats" });
    await userEvent.click(control);
    expect(control.getAttribute("aria-checked")).toBe("true");
    control.focus();
    await userEvent.keyboard(" ");
    expect(control.getAttribute("aria-checked")).toBe("false");
    await userEvent.keyboard("{Enter}");
    expect(onchange.mock.calls).toEqual([[true], [false], [true]]);
  });

  it("reads its hint with it", () => {
    render(Switch, { label: "Sign-up", hint: "New people can make an account." });
    const control = screen.getByRole("switch", { name: "Sign-up" });
    const hint = document.getElementById(control.getAttribute("aria-describedby") ?? "");
    expect(hint?.textContent).toBe("New people can make an account.");
  });

  it("cannot be flipped while busy or disabled, and says why it waits", async () => {
    const onchange = vi.fn();
    render(Switch, { label: "Busy", busy: true, onchange });
    const busy = screen.getByRole("switch", { name: "Busy" });
    expect(busy.getAttribute("aria-busy")).toBe("true");
    await userEvent.click(busy);
    render(Switch, { label: "Locked", disabled: true, onchange });
    await userEvent.click(screen.getByRole("switch", { name: "Locked" }));
    expect(onchange).not.toHaveBeenCalled();
  });

  it("sends on or off in a native form when it has a name", async () => {
    const { container } = render(Switch, { label: "Visits", name: "visits", checked: true });
    const field = container.querySelector<HTMLInputElement>('input[type="hidden"][name="visits"]');
    expect(field?.value).toBe("on");
    await userEvent.click(screen.getByRole("switch", { name: "Visits" }));
    expect(field?.value).toBe("off");
  });

  it("wears its position's colours from the token data, and shows the position by more than colour", async () => {
    render(Switch, { label: "Rules" });
    const control = screen.getByRole("switch", { name: "Rules" });
    expect(control.dataset.clSwitch).toBe("off");
    await userEvent.click(control);
    expect(control.dataset.clSwitch).toBe("on");
    expect(source).toContain('.control[data-position="on"] .knob');
    // It slides by its start inset, so right to left puts on at the other end with no rule of its own
    // (measured in Chromium, 2026-12-20: off at the start, on at the end, both directions).
    expect(source).toContain("inset-inline-start: calc(var(--cl-size-track) - var(--cl-size-knob) - var(--inset))");
    expect(source).not.toContain(":dir(");
    expect(source).toContain("color: var(--mark, transparent)");
    expect(switchTokens.switch.on.rest.mark).toBeTruthy();
    expect("mark" in switchTokens.switch.off.rest).toBe(false);
  });

  it("is built in the interaction's layers: the track sinks and gives, the knob floats over it, hidden from screen readers", () => {
    render(Switch, { label: "Layers" });
    const control = screen.getByRole("switch", { name: "Layers" });
    const track = control.querySelector('[data-layer="surface"]');
    expect(track?.querySelector('[data-layer="wave"]')).toBeTruthy();
    expect(control.querySelector('[data-layer="content"] .mark')).toBeTruthy();
    expect(control.querySelector(".rail")?.getAttribute("aria-hidden")).toBe("true");
  });

  it("has colours as data for each position, and styles no other", () => {
    expect([...variants.switch]).toEqual(Object.keys(meta.variants.position.values));
    expectVariantsStyled(meta, source, { axes: ["position"], variants: variants.switch });
  });
});
