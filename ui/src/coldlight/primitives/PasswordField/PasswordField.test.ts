import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./PasswordField.svelte?raw";
import PasswordField, { strength } from "./PasswordField.svelte";
import { meta, type PasswordWords } from "./PasswordField.variants.ts";

const words: PasswordWords = { show: "Show", hide: "Hide", strength: "Strength", levels: ["Too weak", "Weak", "Fair", "Good", "Strong"] };

describe("PasswordField", () => {
  it("is a password input named by its label, hidden until shown", async () => {
    const { container } = render(PasswordField, { label: "Password", words, value: "secret words here" });
    const input = screen.getByLabelText("Password") as HTMLInputElement;
    expect(input.type).toBe("password");
    expect(input.autocomplete).toBe("new-password");
    const toggle = screen.getByRole("button", { name: "Show" });
    expect(toggle.getAttribute("aria-pressed")).toBe("false");
    await userEvent.click(toggle);
    expect(input.type).toBe("text");
    expect(screen.getByRole("button", { name: "Hide" }).getAttribute("aria-pressed")).toBe("true");
    expect(container.querySelector<HTMLElement>(".password")?.dataset.purpose).toBe(meta.variants.purpose.default);
  });

  it("says how strong a new password is, in words, as it is typed", async () => {
    render(PasswordField, { label: "Password", words });
    expect(screen.queryByRole("meter")).toBeNull();
    await userEvent.type(screen.getByLabelText("Password"), "password123");
    expect(screen.getByRole("meter", { name: "Strength" }).getAttribute("aria-valuetext")).toBe("Too weak");
    await userEvent.clear(screen.getByLabelText("Password"));
    await userEvent.type(screen.getByLabelText("Password"), "a quiet lantern by the orchard");
    expect(screen.getByRole("meter", { name: "Strength" }).getAttribute("aria-valuetext")).toBe("Strong");
    expect(screen.getByText("Strength: Strong")).toBeTruthy();
  });

  it("measures nothing for a password the person already has", () => {
    render(PasswordField, { label: "Password", words, purpose: "current", value: "anything at all" });
    expect(screen.queryByRole("meter")).toBeNull();
    expect((screen.getByLabelText("Password") as HTMLInputElement).autocomplete).toBe("current-password");
  });

  it("scores as the hub refuses: short, common, a run, or made of the person's own names", () => {
    expect(strength("short", 8)).toBe(0);
    expect(strength("password123", 8)).toBe(0);
    expect(strength("Password!", 8)).toBe(0);
    expect(strength("12345678", 8)).toBe(0);
    expect(strength("aaaaaaaa", 8)).toBe(0);
    expect(strength("ada-lovelace-1815", 8, ["ada"])).toBe(0);
    expect(strength("ada-lovelace-1815", 8, ["ada@example.com"])).toBe(0);
    expect(strength("lanternes", 8)).toBe(1);
    expect(strength("Lantern-42", 8)).toBe(2);
    expect(strength("quiet lantern orchard", 8)).toBe(4);
    expect(strength("correct horse battery staple", 8)).toBe(4);
  });

  it("links its error and marks the input invalid", () => {
    render(PasswordField, { label: "Password", words, error: "Choose another." });
    const input = screen.getByLabelText("Password");
    expect(input.getAttribute("aria-invalid")).toBe("true");
    expect(input.getAttribute("aria-describedby")).toContain("error");
  });

  it("styles every variant it declares", () => {
    expectVariantsStyled(meta, source);
  });
});
