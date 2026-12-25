import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { providers as t } from "./content.ts";
import { freshProviders, providersAnswer, staffProviders } from "./fixtures.ts";
import ProvidersView from "./ProvidersView.svelte";

describe("ProvidersView", () => {
  it("shows a tab per kind, with the accounts connected counted", () => {
    render(ProvidersView, { view: { kind: "shown", answer: providersAnswer } });
    const tabs = screen.getAllByRole("tab").map((tab) => tab.textContent?.trim());
    expect(tabs).toEqual(["Domains & DNS (1)", "Email delivery", "Text messages", "Sign-in", "Payments", "Telemetry"]);
  });

  it("lists the account in use with its secret's hint only, then the catalog, recommended first", () => {
    render(ProvidersView, { view: { kind: "shown", answer: providersAnswer } });
    const panel = screen.getByRole("tabpanel");
    expect(within(panel).getByText(t.inUse)).toBeTruthy();
    expect(within(panel).getByText("…4f2a")).toBeTruthy();
    const names = [...panel.querySelectorAll("h3, h2")].map((heading) => heading.textContent?.trim());
    expect(names.indexOf("Cloudflare", 2)).toBeLessThan(names.indexOf("Porkbun"));
    expect(within(panel).getByText(t.recommended)).toBeTruthy();
  });

  it("connects with the provider's own credentials, a secret typed into a password field", async () => {
    const onconnect = vi.fn();
    render(ProvidersView, { view: { kind: "shown", answer: freshProviders }, onconnect });
    const user = userEvent.setup();
    const [, porkbun] = screen.getAllByRole("button", { name: t.connect });
    await user.click(porkbun!);
    const form = document.querySelector<HTMLFormElement>("form[data-provider='porkbun']");
    expect(form).toBeTruthy();
    const key = within(form!).getByLabelText("API key") as HTMLInputElement;
    expect(key.type).toBe("password");
    expect(within(form!).getByText(t.where)).toBeTruthy();
    await user.type(key, "pk1_abc");
    await user.type(within(form!).getByLabelText("Secret API key"), "sk1_def");
    await user.click(within(form!).getByRole("button", { name: t.connect }));
    expect(onconnect).toHaveBeenCalledWith({
      kind: "dns",
      provider: "porkbun",
      label: null,
      credentials: { api_key: "pk1_abc", secret_api_key: "sk1_def" },
    });
  });

  it("lets staff see everything and change nothing", () => {
    render(ProvidersView, { view: { kind: "shown", answer: staffProviders } });
    expect(screen.queryByRole("button", { name: t.connect })).toBeNull();
    expect(screen.queryByRole("button", { name: t.disconnect })).toBeNull();
    expect(screen.getByText("…4f2a")).toBeTruthy();
  });
});
