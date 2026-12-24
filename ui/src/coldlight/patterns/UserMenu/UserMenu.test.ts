import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./UserMenu.svelte?raw";
import UserMenu from "./UserMenu.svelte";
import { initialsOf, meta } from "./UserMenu.variants.ts";

const words = {
  name: "Jesse Example",
  role: "Operator",
  label: "Your menu",
  closeLabel: "Close",
};
const items = [
  {
    label: "Cloud Admin",
    href: "/cloud",
    switch: true,
    detail: "Run the service",
  },
  { label: "Your account", href: "/account" },
];

describe("UserMenu", () => {
  it("is an avatar of the person's initials, named as their menu with the initials it shows", () => {
    render(UserMenu, { ...words, items });
    const button = screen.getByRole("button", { name: `${words.label}, JE` });
    expect(button.textContent?.trim()).toBe("JE");
    expect(button.getAttribute("aria-expanded")).toBe("false");
  });

  it("opens to their name, role, the move to another view, their links and signing out", async () => {
    render(UserMenu, {
      ...words,
      items,
      signOut: { label: "Sign out", action: "/auth/logout" },
    });
    await userEvent.click(screen.getByRole("button", { name: `${words.label}, JE` }));
    const menu = screen.getByRole("dialog", { name: words.name });
    expect(within(menu).getByText(words.role)).toBeTruthy();
    expect(
      within(menu)
        .getByRole("link", { name: /Cloud Admin/ })
        .getAttribute("href"),
    ).toBe("/cloud");
    expect(
      within(menu)
        .getByRole("link", { name: "Your account" })
        .getAttribute("href"),
    ).toBe("/account");
    const out = within(menu).getByRole("button", { name: "Sign out" });
    expect(out.closest("form")?.getAttribute("action")).toBe("/auth/logout");
    expect(out.closest("form")?.getAttribute("method")).toBe("post");
  });

  it("loads a move to another view from the hub, so it opens on that view's own host", async () => {
    render(UserMenu, { ...words, items });
    await userEvent.click(screen.getByRole("button", { name: `${words.label}, JE` }));
    const menu = screen.getByRole("dialog", { name: words.name });
    const cloud = within(menu).getByRole("link", { name: /Cloud Admin/ });
    expect(cloud.hasAttribute("data-sveltekit-reload")).toBe(true);
    const account = within(menu).getByRole("link", { name: "Your account" });
    expect(account.hasAttribute("data-sveltekit-reload")).toBe(false);
  });

  it("says which view the shell is, by its ring and in words", async () => {
    const { container } = render(UserMenu, { ...words, items, view: "admin", here: "In Cloud Admin" });
    expect(
      container.querySelector("[data-view]")?.getAttribute("data-view"),
    ).toBe("admin");
    await userEvent.click(screen.getByRole("button", { name: `${words.label}, JE` }));
    const menu = screen.getByRole("dialog", { name: words.name });
    expect(within(menu).getByText("In Cloud Admin")).toBeTruthy();
  });

  it("takes initials from one or two words, never more than two letters", () => {
    expect(initialsOf("jesse")).toBe("J");
    expect(initialsOf("  Ada  Lovelace King ")).toBe("AL");
    expect(initialsOf("")).toBe("?");
  });

  it("styles every variant it declares", () => {
    expectVariantsStyled(meta, source);
  });
});
