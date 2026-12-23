import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import SignUpView from "./SignUpView.svelte";
import { content } from "./content.ts";
import { fixtures } from "./fixtures.ts";
import { blankPerson, fieldOf, inviteOf, returnOf, sendable } from "./state.ts";

async function fill() {
  await userEvent.type(screen.getByLabelText(content.first), "Grace");
  await userEvent.type(screen.getByLabelText(content.last), "Hopper");
  await userEvent.type(screen.getByLabelText(content.username), "grace");
  await userEvent.type(screen.getByLabelText(content.email), "grace@example.com");
  await userEvent.type(screen.getByLabelText(content.password), "a quiet lantern by the orchard");
  await userEvent.selectOptions(screen.getByLabelText(content.age), "eighteen_or_older");
}

describe("SignUpView", () => {
  it("asks every field, then sends the person and the invite", async () => {
    const onsignup = vi.fn();
    render(SignUpView, { view: { kind: "form", answer: fixtures.open, invite: "" }, onsignup });
    expect(screen.getByText(content.rule.open as string)).toBeTruthy();
    await fill();
    await userEvent.click(screen.getByRole("button", { name: content.submit }));
    expect(onsignup).toHaveBeenCalledWith(
      {
        first_name: "Grace",
        last_name: "Hopper",
        username: "grace",
        email: "grace@example.com",
        password: "a quiet lantern by the orchard",
        age: "eighteen_or_older",
      },
      "",
    );
  });

  it("while sign-ups are closed, sends only with a live invite", async () => {
    const onsignup = vi.fn();
    const { rerender } = render(SignUpView, { view: { kind: "form", answer: fixtures.closed, invite: fixtures.code }, onsignup });
    await fill();
    const send = screen.getByRole("button", { name: content.submit }) as HTMLButtonElement;
    expect(send.disabled).toBe(true);
    await rerender({ view: { kind: "form", answer: fixtures.closed, invite: fixtures.code, check: fixtures.live }, onsignup });
    expect(screen.getByText(content.inviteLive)).toBeTruthy();
    expect(screen.getByText(content.ageHint(18))).toBeTruthy();
    expect(send.disabled).toBe(false);
    await userEvent.click(send);
    expect(onsignup.mock.calls[0]?.[1]).toBe(fixtures.code);
  });

  it("says plainly an invite that does not work, and someone under the age", () => {
    const { unmount } = render(SignUpView, { view: { kind: "form", answer: fixtures.closed, invite: "x", check: fixtures.dead } });
    expect(screen.getByText(content.inviteDead)).toBeTruthy();
    unmount();
    render(SignUpView, { view: { kind: "form", answer: fixtures.open, invite: "" }, error: fixtures.tooYoung });
    expect(screen.getByLabelText(content.age).getAttribute("aria-invalid")).toBe("true");
    expect(screen.getByText(fixtures.tooYoung.message)).toBeTruthy();
  });

  it("tells someone made and waiting that they are on the list", () => {
    render(SignUpView, { view: { kind: "made", waiting: true, next: "/" } });
    expect(screen.getByText(content.made.waiting)).toBeTruthy();
  });

  it("reads the invite from the link and each refusal at its field", () => {
    expect(inviteOf("#invite=9QKD-2M7X")).toBe("9QKD-2M7X");
    expect(inviteOf("")).toBe("");
    expect(returnOf("?return_to=%2Foauth%2Fauthorize%3Fclient_id%3Dc")).toBe("/oauth/authorize?client_id=c");
    expect(returnOf("")).toBeNull();
    expect(fieldOf("invite_invalid")).toBe("invite");
    expect(fieldOf("email_taken")).toBe("email");
    expect(sendable({ kind: "form", answer: fixtures.open, invite: "" }, blankPerson())).toBe(false);
  });
});
