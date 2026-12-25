import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { ApiError } from "../../../../../api/call.ts";
import { settingsList, settingsSave } from "../../../../../api/generated/settings.ts";
import { service as t } from "./content.ts";
import { settings, staffSees } from "./fixtures.ts";
import ServiceView from "./ServiceView.svelte";

const group = (id: string) => document.querySelector<HTMLFormElement>(`form[data-group='${id}']`)!;

describe("ServiceView", () => {
  it("shows a card per group, each setting with its range and words, and what is set at deploy", () => {
    render(ServiceView, { view: { kind: "shown", answer: settings } });
    expect(screen.getByText("New accounts and their limits")).toBeTruthy();
    const length = screen.getByLabelText("Shortest password") as HTMLInputElement;
    expect(length.type).toBe("number");
    expect(length.value).toBe("8");
    expect(length.min).toBe("8");
    expect(length.max).toBe("128");
    expect(screen.getByText(/characters, 8 to 128\./)).toBeTruthy();
    expect(screen.getByText(t.deployTime)).toBeTruthy();
    expect(screen.getByText("public_url")).toBeTruthy();
  });

  it("shows a setting the configuration pins, with where to change it, and never offers it", () => {
    render(ServiceView, { view: { kind: "shown", answer: settings } });
    const pinned = screen.getByLabelText("New accounts per address, per hour") as HTMLInputElement;
    expect(pinned.disabled).toBe(true);
    expect(screen.getByText(/Set by this hub's configuration \(tenancy\.starts_per_hour\)/)).toBeTruthy();
  });

  it("saves one group with every value it offers, a switch as on or off, the pinned one left out", async () => {
    const onsave = vi.fn();
    render(ServiceView, { view: { kind: "shown", answer: settings }, onsave });
    const user = userEvent.setup();
    const signUp = group("sign-up");
    await user.click(within(signUp).getByRole("switch", { name: "Connect an AI with no sign-in" }));
    const who = within(signUp).getByLabelText("Who gets in");
    await user.clear(who);
    await user.type(who, "open");
    await user.click(within(signUp).getByRole("button", { name: t.save }));
    expect(onsave).toHaveBeenCalledWith("sign-up", { "tenancy.anonymous_connect": "off", "tenancy.sign_up": "open" });

    const length = within(group("passwords")).getByLabelText("Shortest password");
    await user.clear(length);
    await user.type(length, "16");
    await user.click(within(group("passwords")).getByRole("button", { name: t.save }));
    expect(onsave).toHaveBeenLastCalledWith("passwords", { "passwords.min_length": "16" });
  });

  it("says what a save changed, on its own card", () => {
    render(ServiceView, { view: { kind: "shown", answer: settings, saved: { group: "passwords", changed: ["passwords.min_length"] } } });
    const status = within(group("passwords")).getByRole("status");
    expect(status.textContent).toContain(t.saved("Passwords"));
    expect(status.textContent).toContain("passwords.min_length");
  });

  it("says why a save was refused, on that card, in the hub's words", () => {
    const error = new ApiError("invalid_settings", "Nothing was saved. Shortest password is 8 to 128 characters.", "/cloud/settings/service", 400);
    render(ServiceView, { view: { kind: "shown", answer: settings, error: { group: "passwords", error } } });
    const alert = within(group("passwords")).getByRole("alert");
    expect(alert.textContent).toContain(t.refusals.invalid_settings?.title);
    expect(alert.textContent).toContain(error.message);
  });

  it("lets staff see every setting and change none", () => {
    render(ServiceView, { view: { kind: "shown", answer: staffSees } });
    expect(screen.queryByRole("button", { name: t.save })).toBeNull();
    expect((screen.getByLabelText("Shortest password") as HTMLInputElement).disabled).toBe(true);
  });

  it("has words for every refusal the settings endpoints declare", () => {
    for (const code of [...settingsList.refusals, ...settingsSave.refusals]) {
      expect(t.refusals[code], code).toBeTruthy();
    }
  });
});
