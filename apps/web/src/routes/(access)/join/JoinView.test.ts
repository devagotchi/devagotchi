import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { identityWelcomeCheck, identityWelcomeSet } from "../../../api/generated/identity.ts";
import JoinView from "./JoinView.svelte";
import { content } from "./content.ts";
import { fixtures } from "./fixtures.ts";
import { refusedView, tokenOf } from "./state.ts";

describe("JoinView", () => {
  it("says what the account gives: the plan, the team's note and the offers, as the engine wrote them", () => {
    render(JoinView, { view: { kind: "ready", check: fixtures.check } });
    expect(screen.getByText(content.ready.hello("Grace"))).toBeTruthy();
    for (const line of [...fixtures.check.receives, ...fixtures.check.offers]) expect(screen.getByText(line)).toBeTruthy();
    expect(screen.getByText(fixtures.check.note)).toBeTruthy();
    expect((screen.getByLabelText(content.set.email) as HTMLInputElement).value).toBe("grace@example.com");
  });

  it("leaves out what the link does not give", () => {
    render(JoinView, { view: { kind: "ready", check: fixtures.plain } });
    expect(screen.queryByText(content.ready.note)).toBeNull();
    expect(screen.queryByText(content.ready.offers)).toBeNull();
  });

  it("greets someone added with no first name, as their plan may ask none", () => {
    render(JoinView, { view: { kind: "ready", check: { ...fixtures.plain, first_name: "" } } });
    expect(screen.getByText(content.ready.hello(""))).toBeTruthy();
    expect(content.ready.hello("")).toBe("Welcome.");
  });

  it("takes the password with its strength, and shows a refusal at the field", async () => {
    const onset = vi.fn();
    const { rerender } = render(JoinView, { view: { kind: "ready", check: fixtures.check }, onset });
    await userEvent.type(screen.getByLabelText(content.set.password), "the harbour lights at dawn");
    expect(screen.getByRole("meter", { name: content.password.strength }).getAttribute("aria-valuetext")).toBe("Strong");
    await userEvent.click(screen.getByRole("button", { name: content.set.submit }));
    expect(onset).toHaveBeenCalledWith("the harbour lights at dawn");
    await rerender({ view: { kind: "ready", check: fixtures.check }, error: fixtures.weak, onset });
    expect(screen.getByLabelText(content.set.password).getAttribute("aria-invalid")).toBe("true");
  });

  it("offers a way in when the link no longer works: sign in, or a password reset", () => {
    render(JoinView, { view: { kind: "spent" } });
    expect(screen.getByText(content.spent.title)).toBeTruthy();
    expect(screen.getByRole("link", { name: content.spent.signIn }).getAttribute("href")).toBe(content.paths.signIn);
    expect(screen.getByRole("link", { name: content.spent.reset }).getAttribute("href")).toBe(content.paths.reset);
    expect(screen.queryByLabelText(content.set.password)).toBeNull();
  });

  it("reads the link's token, and a link that does not work apart from a hub that does not answer", () => {
    expect(tokenOf("#dgl_abc")).toBe("dgl_abc");
    expect(tokenOf("")).toBe("");
    expect(refusedView(fixtures.invalid).kind).toBe("spent");
    expect(refusedView(fixtures.store).kind).toBe("refused");
  });

  it("has words for every refusal the welcome's endpoints declare", () => {
    for (const endpoint of [identityWelcomeCheck, identityWelcomeSet]) {
      for (const code of endpoint.refusals) expect(content.refusals[code], code).toBeTruthy();
    }
  });
});
