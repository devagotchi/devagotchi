import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { inputGet, inputSubmit } from "../../../api/generated/input.ts";
import InputView from "./InputView.svelte";
import { content } from "./content.ts";
import { choiceAndSecret, done, expired, keyKept, keyRefused, notYours, resendKey, signedOut, unavailable } from "./fixtures.ts";
import { meta } from "./meta.ts";

const KEY = "re_typed_by_the_person_1234";

describe("InputView", () => {
  it("says it is reading the request", () => {
    render(InputView, { view: { kind: "loading" } });
    expect(screen.getByRole("status").textContent).toBe(content.loading);
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(content.title);
  });

  it("shows what answering does, who asked and until when", () => {
    render(InputView, { view: { kind: "asking", request: resendKey } });
    expect(screen.getByRole("heading", { name: resendKey.summary })).toBeTruthy();
    expect(screen.getByText(content.asked.by("Claude"), { exact: false })).toBeTruthy();
    expect(screen.getByText(content.asked.until(content.time(resendKey.expires_at)), { exact: false })).toBeTruthy();
  });

  it("asks a secret in a password field, with where to make one", () => {
    render(InputView, { view: { kind: "asking", request: resendKey } });
    const [question] = resendKey.questions;
    const field = screen.getByLabelText(question?.question ?? "");
    expect(field.getAttribute("type")).toBe("password");
    expect(field.getAttribute("autocomplete")).toBe("off");
    expect(screen.getByText(content.asked.secretHint, { exact: false })).toBeTruthy();
    expect(screen.getByRole("link", { name: content.asked.makeOne }).getAttribute("href")).toBe(question?.link);
    expect((screen.getByRole("button", { name: content.asked.submit }) as HTMLButtonElement).disabled).toBe(true);
  });

  it("sends the key, trimmed, and empties the field at once", async () => {
    const onanswer = vi.fn();
    render(InputView, { view: { kind: "asking", request: resendKey }, onanswer });
    const field = screen.getByLabelText(resendKey.questions[0]?.question ?? "") as HTMLInputElement;
    await userEvent.type(field, `  ${KEY}  `);
    await userEvent.click(screen.getByRole("button", { name: content.asked.submit }));
    expect(onanswer).toHaveBeenCalledWith({ key: KEY });
    expect(field.value).toBe("");
    expect(document.body.innerHTML).not.toContain(KEY);
  });

  it("asks a choice as an ordinary field and a secret as a password, and sends both", async () => {
    const onanswer = vi.fn();
    render(InputView, { view: { kind: "asking", request: choiceAndSecret }, onanswer });
    expect(screen.getByText(content.asked.byUnknown, { exact: false })).toBeTruthy();
    const choice = screen.getByRole("combobox", { name: "Which region?" }) as HTMLSelectElement;
    expect([...choice.options].map((option) => option.value)).toEqual(["", "eu", "us"]);
    await userEvent.selectOptions(choice, "us");
    expect((screen.getByRole("button", { name: content.asked.submit }) as HTMLButtonElement).disabled).toBe(true);
    await userEvent.type(screen.getByLabelText("Your GitHub key"), KEY);
    await userEvent.click(screen.getByRole("button", { name: content.asked.submit }));
    expect(onanswer).toHaveBeenCalledWith({ region: "us", key: KEY });
  });

  it("lets an empty secret keep the one already kept", async () => {
    const onanswer = vi.fn();
    render(InputView, { view: { kind: "asking", request: keyKept }, onanswer });
    expect(screen.getByText(content.asked.keptHint, { exact: false })).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.asked.submit }));
    expect(onanswer).toHaveBeenCalledWith({ key: "" });
  });

  it("holds the form while the hub checks the answer", () => {
    render(InputView, { view: { kind: "asking", request: resendKey, sending: true } });
    expect(screen.getByRole("button", { name: content.asked.sending }).getAttribute("aria-busy")).toBe("true");
  });

  it("says why a key was refused, never the key, and lets the person try again", async () => {
    const onretry = vi.fn();
    render(InputView, { view: { kind: "asking", request: resendKey, error: keyRefused }, onretry });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(content.refusals.key_refused?.title);
    expect(alert.textContent).toContain(keyRefused.message);
    expect(screen.getByLabelText(resendKey.questions[0]?.question ?? "")).toBeTruthy();
    await userEvent.click(within(alert).getByRole("button", { name: content.refusals.key_refused?.action }));
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("shows what answering recorded and the key only as set", () => {
    render(InputView, { view: { kind: "answered", request: resendKey, answered: done } });
    const said = screen.getByRole("status").textContent ?? "";
    expect(said).toContain(content.answered.title);
    expect(said).toContain(done.recorded);
    expect(screen.getByText(content.answered.secret("Resend (email) key"))).toBeTruthy();
    expect(screen.queryByRole("textbox")).toBeNull();
    expect(document.querySelector("input")).toBeNull();
  });

  it("sends someone signed out to sign in, back to this request", async () => {
    const onnext = vi.fn();
    render(InputView, { view: { kind: "refused", error: signedOut }, onnext });
    await userEvent.click(screen.getByRole("button", { name: content.refusals.sign_in_required?.action }));
    expect(onnext).toHaveBeenCalledWith(signedOut.next);
  });

  it("asks nothing of an account the request was not made for", () => {
    render(InputView, { view: { kind: "refused", error: notYours }, onretry: () => {} });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(content.refusals.input_not_yours?.title);
    expect(alert.textContent).toContain(notYours.next);
    expect(document.querySelector("input")).toBeNull();
  });

  it("says a request past its time has ended", () => {
    render(InputView, { view: { kind: "refused", error: expired }, onretry: () => {} });
    expect(screen.getByRole("alert").textContent).toContain(content.refusals.input_expired?.title);
  });

  it("reads out a next that is words, and offers to try again", async () => {
    const onretry = vi.fn();
    render(InputView, { view: { kind: "refused", error: unavailable }, onretry });
    expect(screen.getByRole("alert").textContent).toContain(unavailable.next);
    await userEvent.click(screen.getByRole("button", { name: content.refusals.issuer_unavailable?.action }));
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("has words for every refusal the two endpoints declare, and for a link that is not whole", () => {
    for (const code of [...inputGet.refusals, ...inputSubmit.refusals, content.noRequest.code]) {
      expect(content.refusals[code], code).toBeTruthy();
    }
  });

  it("is a person's page, which no AI calls", () => {
    expect([inputGet.ai.kind, inputSubmit.ai.kind]).toEqual(["person_only", "person_only"]);
    expect(meta.label).toBeTruthy();
  });
});
