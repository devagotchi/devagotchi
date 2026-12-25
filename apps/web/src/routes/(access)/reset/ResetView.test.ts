import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { identityPasswordReset, identityPasswordResetAsk, identityPasswordResetGet } from "../../../api/generated/identity.ts";
import ResetView from "./ResetView.svelte";
import { content } from "./content.ts";
import { fixtures } from "./fixtures.ts";
import { tokenOf, viewOf } from "./state.ts";

describe("ResetView", () => {
  it("asks for the address or username and sends it", async () => {
    const onask = vi.fn();
    render(ResetView, { view: { kind: "ask", answer: fixtures.mail }, onask });
    await userEvent.type(screen.getByLabelText(content.ask.login), "ada@example.com");
    await userEvent.click(screen.getByRole("button", { name: content.ask.submit }));
    expect(onask).toHaveBeenCalledWith("ada@example.com");
  });

  it("says plainly when the hub cannot mail a link", () => {
    render(ResetView, { view: { kind: "ask", answer: fixtures.noMail } });
    expect(screen.getByText(content.ask.noMail)).toBeTruthy();
    expect(screen.queryByRole("button", { name: content.ask.submit })).toBeNull();
  });

  it("says the same whoever asked", () => {
    render(ResetView, { view: { kind: "asked", minutes: 30 } });
    expect(screen.getByText(content.asked.body(30))).toBeTruthy();
  });

  it("takes the new password with its strength, and shows a refusal at the field", async () => {
    const onset = vi.fn();
    const { rerender } = render(ResetView, { view: { kind: "set", answer: fixtures.mail, token: fixtures.token }, onset });
    await userEvent.type(screen.getByLabelText(content.set.password), "the harbour lights at dawn");
    expect(screen.getByRole("meter", { name: content.password.strength }).getAttribute("aria-valuetext")).toBe("Strong");
    await userEvent.click(screen.getByRole("button", { name: content.set.submit }));
    expect(onset).toHaveBeenCalledWith("the harbour lights at dawn");
    await rerender({ view: { kind: "set", answer: fixtures.mail, token: fixtures.token }, error: fixtures.weak, onset });
    expect(screen.getByLabelText(content.set.password).getAttribute("aria-invalid")).toBe("true");
  });

  it("reads the link's token and opens the step it calls for", () => {
    expect(tokenOf("#dgl_abc")).toBe("dgl_abc");
    expect(viewOf(fixtures.mail, "").kind).toBe("ask");
    expect(viewOf(fixtures.mail, "dgl_abc").kind).toBe("set");
  });

  it("has words for every refusal the reset's endpoints declare", () => {
    for (const endpoint of [identityPasswordResetGet, identityPasswordResetAsk, identityPasswordReset]) {
      for (const code of endpoint.refusals) expect(content.refusals[code], code).toBeTruthy();
    }
  });
});
