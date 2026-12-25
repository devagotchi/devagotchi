import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { ApiError } from "../../../api/call.ts";
import { identityProfileGet, identityProfileSet, identityUsernameCheck } from "../../../api/generated/identity.ts";
import WelcomeView from "./WelcomeView.svelte";
import { content } from "./content.ts";
import { claimed, filled, free, nameless, staff, taken } from "./fixtures.ts";
import { profileOf, suggestion, takeable } from "./state.ts";

describe("WelcomeView", () => {
  it("starts from what the engine has: a suggested username, the address the password signs in with, Google offered", () => {
    render(WelcomeView, { view: { kind: "shown", profile: claimed } });
    expect((screen.getByLabelText(content.username) as HTMLInputElement).value).toBe("jesse");
    expect((screen.getByLabelText(content.first) as HTMLInputElement).value).toBe("");
    expect((screen.getByLabelText(content.last) as HTMLInputElement).value).toBe("");
    expect(screen.getByText(content.ageHint(18))).toBeTruthy();
    const address = screen.getByLabelText(content.email) as HTMLInputElement;
    expect(address.value).toBe("jesse@example.com");
    expect(address.readOnly).toBe(true);
    expect(screen.getByRole("link", { name: content.google.label }).getAttribute("href")).toBe(claimed.google.href);
  });

  it("asks about the username as it is typed and saves only a free one with every field", async () => {
    const onusername = vi.fn();
    const onsave = vi.fn();
    const { rerender } = render(WelcomeView, { view: { kind: "shown", profile: claimed }, onusername, onsave });
    expect(onusername).toHaveBeenLastCalledWith("jesse");
    const save = screen.getByRole("button", { name: content.save });
    expect((save as HTMLButtonElement).disabled).toBe(true);
    await rerender({ view: { kind: "shown", profile: claimed }, onusername, onsave, check: taken });
    expect(screen.getByText(taken.message)).toBeTruthy();
    expect((save as HTMLButtonElement).disabled).toBe(true);
    await rerender({ view: { kind: "shown", profile: claimed }, onusername, onsave, check: free });
    await userEvent.type(screen.getByLabelText(content.first), "Jesse");
    await userEvent.type(screen.getByLabelText(content.last), "Example");
    expect((save as HTMLButtonElement).disabled).toBe(true);
    await userEvent.selectOptions(screen.getByLabelText(content.age), "eighteen_or_older");
    expect((save as HTMLButtonElement).disabled).toBe(false);
    await userEvent.click(save);
    expect(onsave).toHaveBeenCalledWith({
      username: "jesse",
      first_name: "Jesse",
      last_name: "Example",
      email: "",
      age: "eighteen_or_older",
    });
  });

  it("says Google is linked once it filled the name and address", () => {
    render(WelcomeView, { view: { kind: "shown", profile: filled } });
    expect(screen.getByText(content.googleLinked)).toBeTruthy();
    expect((screen.getByLabelText(content.first) as HTMLInputElement).value).toBe("Jesse");
    expect((screen.getByLabelText(content.last) as HTMLInputElement).value).toBe("Example");
    expect((screen.getByLabelText(content.email) as HTMLInputElement).readOnly).toBe(false);
  });

  it("refuses someone under the age at the age field", () => {
    const error = new ApiError("too_young", "You need to be 16 or older to make an account here. Nothing was saved.", "/welcome", 400);
    render(WelcomeView, { view: { kind: "shown", profile: filled }, saveError: error });
    expect(screen.getByLabelText(content.age).getAttribute("aria-invalid")).toBe("true");
    expect(screen.getByText(error.message)).toBeTruthy();
  });

  it("shows a refusal in the engine's words", () => {
    const error = new ApiError("sign_in_required", "Sign in to finish your account.", "/auth/login?return_to=/welcome", 401);
    render(WelcomeView, { view: { kind: "refused", error } });
    expect(screen.getByText(error.message)).toBeTruthy();
  });

  it("suggests from the name, or from the address when the name is a placeholder", () => {
    expect(suggestion(claimed)).toBe("jesse");
    expect(suggestion(filled)).toBe("jesse-example");
    expect(takeable(free, " Jesse ")).toBe(true);
    expect(takeable(free, "jess")).toBe(false);
  });

  it("asks only what this kind of account is asked: no age of staff, an optional name marked so", async () => {
    const onsave = vi.fn();
    const { rerender } = render(WelcomeView, { view: { kind: "shown", profile: staff }, onsave });
    await rerender({ view: { kind: "shown", profile: staff }, onsave, check: free });
    expect(screen.queryByLabelText(content.age)).toBeNull();
    expect((screen.getByLabelText(content.optional(content.last)) as HTMLInputElement).required).toBe(false);
    await userEvent.type(screen.getByLabelText(content.first), "Jesse");
    const save = screen.getByRole("button", { name: content.save }) as HTMLButtonElement;
    expect(save.disabled).toBe(false);
    await userEvent.click(save);
    const [choice] = onsave.mock.calls[0] as [Parameters<typeof profileOf>[1]];
    expect(profileOf(staff, choice)).toEqual({ username: "jesse", first_name: "Jesse", last_name: "", email: null, age: null });
  });

  it("shows no name fields to an account whose plan is asked none", () => {
    render(WelcomeView, { view: { kind: "shown", profile: nameless }, check: free });
    expect(screen.queryByLabelText(content.first)).toBeNull();
    expect(screen.queryByLabelText(content.last)).toBeNull();
    expect(screen.getByLabelText(content.age)).toBeTruthy();
  });

  it("has words for every refusal the profile's endpoints declare", () => {
    for (const endpoint of [identityProfileGet, identityUsernameCheck, identityProfileSet]) {
      for (const code of endpoint.refusals) expect(content.refusals[code], code).toBeTruthy();
    }
  });
});
