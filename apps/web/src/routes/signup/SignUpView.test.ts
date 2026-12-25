import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import SignUpView from "./SignUpView.svelte";
import { content } from "./content.ts";
import { fixtures } from "./fixtures.ts";
import { blankPerson, fieldOf, inviteOf, personOf, returnOf, sendable } from "./state.ts";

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
  it("shows what a person's invite gives, the team's note and the offers, and fills in its address", async () => {
    render(SignUpView, { view: { kind: "form", answer: fixtures.closed, invite: fixtures.code, check: fixtures.toGrace } });
    expect(screen.getByText(content.inviteFor("grace@example.com"))).toBeTruthy();
    expect(screen.getByRole("list", { name: content.receives }).textContent).toContain("The Pro plan ($12 a month)");
    expect(screen.getByRole("list", { name: content.offers }).textContent).toContain("20% off for life");
    expect(screen.getByText(/full access during early release/)).toBeTruthy();
    expect((screen.getByLabelText(content.email) as HTMLInputElement).value).toBe("grace@example.com");
  });

  it("shows the friendly address an invite gives among what they receive, or that it cannot be theirs now", () => {
    const { unmount } = render(SignUpView, { view: { kind: "form", answer: fixtures.closed, invite: fixtures.code, check: fixtures.withAddress } });
    expect(screen.getByRole("list", { name: content.receives }).textContent).toContain("Your own address: https://grace-hopper.hub.example.test");
    expect(screen.queryByText(content.addressGone("https://grace-hopper.hub.example.test"))).toBeNull();
    unmount();
    render(SignUpView, { view: { kind: "form", answer: fixtures.closed, invite: fixtures.code, check: fixtures.addressGone } });
    expect(screen.getByRole("list", { name: content.receives }).textContent).not.toContain("Your own address");
    expect(screen.getByText(content.addressGone("https://grace-hopper.hub.example.test"))).toBeTruthy();
  });

  it("once made, says where the space answers: at its friendly address, or why not", () => {
    const { unmount } = render(SignUpView, { view: { kind: "made", waiting: false, next: "/", address: fixtures.given } });
    expect(screen.getByText(content.made.given)).toBeTruthy();
    expect(screen.getByText(fixtures.given.message)).toBeTruthy();
    expect(screen.getByRole("link", { name: content.made.open })).toBeTruthy();
    unmount();
    render(SignUpView, { view: { kind: "made", waiting: false, next: "/", address: fixtures.kept } });
    expect(screen.getByText(content.made.kept)).toBeTruthy();
    expect(screen.getByText(fixtures.kept.message)).toBeTruthy();
  });

  it("asks only the fields the hub asks, marking the optional ones, and sends without them", async () => {
    const onsignup = vi.fn();
    render(SignUpView, { view: { kind: "form", answer: fixtures.lean, invite: "" }, onsignup });
    expect(screen.queryByLabelText(content.first)).toBeNull();
    expect((screen.getByLabelText(content.optional(content.last)) as HTMLInputElement).required).toBe(false);
    expect((screen.getByLabelText(content.optional(content.age)) as HTMLSelectElement).required).toBe(false);
    await userEvent.type(screen.getByLabelText(content.username), "grace");
    await userEvent.type(screen.getByLabelText(content.email), "grace@example.com");
    await userEvent.type(screen.getByLabelText(content.password), "a quiet lantern by the orchard");
    await userEvent.click(screen.getByRole("button", { name: content.submit }));
    const [person] = onsignup.mock.calls[0] as [Parameters<typeof personOf>[0]];
    expect(personOf(person, fixtures.lean.fields)).toEqual({
      username: "grace",
      email: "grace@example.com",
      first_name: "",
      last_name: "",
      password: "a quiet lantern by the orchard",
      age: null,
    });
  });

  it("follows the invite's plan: no age asked there", () => {
    render(SignUpView, { view: { kind: "form", answer: fixtures.closed, invite: fixtures.code, check: fixtures.noAge } });
    expect(screen.queryByLabelText(content.age)).toBeNull();
    expect(screen.getByLabelText(content.first)).toBeTruthy();
  });

  it("takes an invite to an account it has into that account, or asks to sign in to it first", async () => {
    const onaccept = vi.fn();
    const yours = { ...fixtures.toGrace, account: true, yours: true };
    const { unmount } = render(SignUpView, { view: { kind: "form", answer: fixtures.closed, invite: fixtures.code, check: yours }, onaccept });
    expect(screen.queryByRole("button", { name: content.submit })).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: content.yours.accept }));
    expect(onaccept).toHaveBeenCalledWith(fixtures.code);
    unmount();
    const theirs = { ...fixtures.toGrace, account: true, yours: false };
    render(SignUpView, { view: { kind: "form", answer: fixtures.closed, invite: fixtures.code, check: theirs } });
    expect(screen.getByText(content.signInFirst.title)).toBeTruthy();
    expect(screen.queryByRole("button", { name: content.yours.accept })).toBeNull();
    expect(fieldOf("invite_for_another")).toBe("email");
  });
});
