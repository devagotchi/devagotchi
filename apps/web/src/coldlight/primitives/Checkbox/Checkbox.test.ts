import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Checkbox.svelte?raw";
import Checkbox from "./Checkbox.svelte";
import { meta } from "./Checkbox.variants.ts";

describe("Checkbox", () => {
  it("is a checkbox named by its words, unticked until told otherwise", () => {
    render(Checkbox, { label: "Replace what app.example.com points at now" });
    const box = screen.getByRole("checkbox", { name: "Replace what app.example.com points at now" }) as HTMLInputElement;
    expect(box.checked).toBe(false);
    expect(box.type).toBe("checkbox");
  });

  it("ticks by its box, by its words and by the keyboard, and says each new state", async () => {
    const onchange = vi.fn();
    render(Checkbox, { label: "Replace it", onchange });
    const box = screen.getByRole("checkbox", { name: "Replace it" }) as HTMLInputElement;
    const user = userEvent.setup();
    await user.click(box);
    expect(box.checked).toBe(true);
    await user.click(screen.getByText("Replace it"));
    expect(box.checked).toBe(false);
    box.focus();
    await user.keyboard(" ");
    expect(box.checked).toBe(true);
    expect(onchange.mock.calls).toEqual([[true], [false], [true]]);
  });

  it("reads its hint with it", () => {
    render(Checkbox, { label: "Replace it", hint: "It moves app.example.com to this server." });
    const box = screen.getByRole("checkbox", { name: "Replace it" });
    const hint = document.getElementById(box.getAttribute("aria-describedby") ?? "");
    expect(hint?.textContent).toBe("It moves app.example.com to this server.");
  });

  it("starts ticked when given, and cannot change while disabled", async () => {
    const onchange = vi.fn();
    render(Checkbox, { label: "Locked", checked: true, disabled: true, onchange });
    const box = screen.getByRole("checkbox", { name: "Locked" }) as HTMLInputElement;
    expect(box.checked).toBe(true);
    await userEvent.setup().click(box);
    expect(box.checked).toBe(true);
    expect(onchange).not.toHaveBeenCalled();
  });

  it("sends its value in a native form when ticked", async () => {
    render(Checkbox, { label: "Replace it", name: "replace", value: "app.example.com" });
    const box = screen.getByRole("checkbox", { name: "Replace it" }) as HTMLInputElement;
    expect(box.name).toBe("replace");
    expect(box.value).toBe("app.example.com");
  });

  it("can keep its words for screen readers alone, still its name", () => {
    render(Checkbox, { label: "Choose acme", words: "hidden" });
    const box = screen.getByRole("checkbox", { name: "Choose acme" });
    expect(box.closest("label")?.dataset.words).toBe("hidden");
  });

  it("says mixed when only some of what it stands for are ticked, and ticking clears it", async () => {
    render(Checkbox, { label: "Choose every row", indeterminate: true });
    const box = screen.getByRole("checkbox", { name: "Choose every row" }) as HTMLInputElement;
    expect(box.indeterminate).toBe(true);
    await userEvent.setup().click(box);
    expect(box.indeterminate).toBe(false);
    expect(box.checked).toBe(true);
  });

  it("styles every variant it declares, and no other", () => {
    expect(Object.keys(meta.variants)).toEqual(["words"]);
    expectVariantsStyled(meta, source);
  });
});
