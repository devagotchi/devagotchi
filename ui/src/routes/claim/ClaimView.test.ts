import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import ClaimView from "./ClaimView.svelte";
import { content } from "./content.ts";
import { fixtures } from "./fixtures.ts";
import { codeOf, fieldOf, mailNeeds, viewOf } from "./state.ts";

describe("ClaimView", () => {
  it("fills the code from the link and sends it with the built-in password", async () => {
    const onclaim = vi.fn();
    render(ClaimView, { view: { kind: "open", answer: fixtures.open, code: fixtures.code }, onclaim });
    expect((screen.getByLabelText(content.open.code) as HTMLInputElement).value).toBe(fixtures.code);
    const send = screen.getByRole("button", { name: content.open.submit });
    expect((send as HTMLButtonElement).disabled).toBe(true);
    await userEvent.type(screen.getByLabelText(content.open.password), "correct horse battery staple");
    expect(screen.getByRole("meter", { name: content.password.strength }).getAttribute("aria-valuetext")).toBe("Strong");
    await userEvent.click(send);
    expect(onclaim).toHaveBeenCalledWith(fixtures.code, "correct horse battery staple");
  });

  it("shows a wrong code at the code field", () => {
    render(ClaimView, { view: { kind: "open", answer: fixtures.open, code: "0000" }, error: fixtures.wrongCode });
    const field = screen.getByLabelText(content.open.code);
    expect(field.getAttribute("aria-invalid")).toBe("true");
    expect(screen.getByText(fixtures.wrongCode.message)).toBeTruthy();
  });

  it("asks every field of the master account, and sends them once all are filled", async () => {
    const onmaster = vi.fn();
    render(ClaimView, { view: { kind: "master", answer: fixtures.master }, onmaster });
    const send = screen.getByRole("button", { name: content.master.submit }) as HTMLButtonElement;
    await userEvent.type(screen.getByLabelText(content.master.first), "Ada");
    await userEvent.type(screen.getByLabelText(content.master.last), "Lovelace");
    await userEvent.type(screen.getByLabelText(content.master.username), "ada");
    await userEvent.type(screen.getByLabelText(content.master.email), "ada@example.com");
    await userEvent.type(screen.getByLabelText(content.master.password), "a quiet lantern by the orchard");
    expect(send.disabled).toBe(true);
    await userEvent.selectOptions(screen.getByLabelText(content.master.age), "eighteen_or_older");
    await userEvent.click(send);
    expect(onmaster).toHaveBeenCalledWith({
      first_name: "Ada",
      last_name: "Lovelace",
      username: "ada",
      email: "ada@example.com",
      password: "a quiet lantern by the orchard",
      age: "eighteen_or_older",
    });
  });

  it("refuses someone under the age at the age field, in plain words", () => {
    render(ClaimView, { view: { kind: "master", answer: fixtures.master }, error: fixtures.tooYoung });
    expect(screen.getByLabelText(content.master.age).getAttribute("aria-invalid")).toBe("true");
    expect(screen.getByText(fixtures.tooYoung.message)).toBeTruthy();
  });

  it("sends a claimed hub's visitor to sign in", () => {
    render(ClaimView, { view: { kind: "done", answer: fixtures.done } });
    expect(screen.getByText(content.done.title)).toBeTruthy();
    expect(screen.getByRole("link", { name: content.done.signIn }).getAttribute("href")).toBe(content.paths.signIn);
  });

  it("offers a fresh link by email when the hub can send one, and says only that one is on its way", async () => {
    const onmail = vi.fn();
    const { rerender } = render(ClaimView, { view: { kind: "open", answer: fixtures.open, code: "" }, onmail });
    expect(screen.getByText(content.mail.intro(60))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.mail.submit }));
    expect(onmail).toHaveBeenCalledOnce();
    await rerender({ view: { kind: "open", answer: fixtures.open, code: "" }, mail: { kind: "sent", minutes: 60 }, onmail });
    expect(screen.getByText(content.mail.sent(60))).toBeTruthy();
    expect(screen.queryByRole("button", { name: content.mail.submit })).toBeNull();
  });

  it("shows a refusal of the fresh link in plain words, and lets them ask again", async () => {
    const onmail = vi.fn();
    render(ClaimView, { view: { kind: "open", answer: fixtures.open, code: "" }, mail: { kind: "refused", error: fixtures.alreadySent }, onmail });
    expect(screen.getByText(content.refusals.already_sent ?? "the refusal's title")).toBeTruthy();
    expect(screen.getByText(fixtures.alreadySent.message)).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.mail.submit }));
    expect(onmail).toHaveBeenCalledOnce();
  });

  it("never draws a dead button: without an owner address or mail it says what the hub needs", () => {
    for (const [answer, needs] of [
      [fixtures.openNoOwner, content.mail.needs.owner_email],
      [fixtures.openNoMail, content.mail.needs.mail],
      [fixtures.openNeither, content.mail.needs.both],
    ] as const) {
      const { unmount } = render(ClaimView, { view: { kind: "open", answer, code: "" } });
      expect(screen.getByText(needs)).toBeTruthy();
      expect(screen.queryByRole("button", { name: content.mail.submit })).toBeNull();
      unmount();
    }
  });

  it("offers no fresh link once the claim is past its first step", () => {
    render(ClaimView, { view: { kind: "master", answer: fixtures.master } });
    expect(screen.queryByText(content.mail.card)).toBeNull();
  });

  it("reads the code from the fragment and each answer as its step", () => {
    expect(codeOf("#7K2M-Q9XD")).toBe("7K2M-Q9XD");
    expect(codeOf("")).toBe("");
    expect(viewOf(fixtures.open, "x").kind).toBe("open");
    expect(viewOf(fixtures.master, "").kind).toBe("master");
    expect(viewOf(fixtures.done, "").kind).toBe("done");
    expect(viewOf(fixtures.notHere, "").kind).toBe("not_here");
    expect(fieldOf("username_taken")).toBe("username");
    expect(fieldOf("password_weak")).toBe("password");
    expect(fieldOf("issuer_unavailable")).toBeUndefined();
    expect(mailNeeds(fixtures.open.mail)).toBeUndefined();
    expect(mailNeeds(fixtures.openNoOwner.mail)).toBe("owner_email");
    expect(mailNeeds(fixtures.openNoMail.mail)).toBe("mail");
    expect(mailNeeds(fixtures.openNeither.mail)).toBe("both");
    expect(mailNeeds(fixtures.master.mail)).toBeUndefined();
  });
});
