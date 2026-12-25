import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { email as t } from "./content.ts";
import EmailView from "./EmailView.svelte";
import { byHand, installed, sending, staff, toSet } from "./fixtures.ts";
import { groupsOf, saveOf, settable } from "./state.ts";

// jsdom has no showModal(): open and close only set the attribute, as the browser does.
const native = { show: HTMLDialogElement.prototype.showModal, close: HTMLDialogElement.prototype.close };
beforeAll(() => {
  HTMLDialogElement.prototype.showModal = function (this: HTMLDialogElement) {
    this.setAttribute("open", "");
  };
  HTMLDialogElement.prototype.close = function (this: HTMLDialogElement) {
    this.removeAttribute("open");
  };
});
afterAll(() => {
  HTMLDialogElement.prototype.showModal = native.show;
  HTMLDialogElement.prototype.close = native.close;
});

describe("EmailView", () => {
  it("shows how mail goes now, its sender, and a secret as its hint only", () => {
    render(EmailView, { view: { kind: "shown", answer: sending }, records: { kind: "shown", answer: toSet } });
    expect(screen.getByText(t.status.sending("Postmark"))).toBeTruthy();
    expect(screen.getByText("Service <service@example.com>")).toBeTruthy();
    expect(screen.getByText("…4f2a")).toBeTruthy();
  });

  it("offers the providers grouped: mailboxes, sending services, then any server", () => {
    expect(groupsOf(installed.providers).map((each) => each.group)).toEqual(["mailbox", "api", "custom"]);
    render(EmailView, { view: { kind: "shown", answer: installed }, records: { kind: "loading" } });
    const options = within(screen.getByLabelText(t.choose.provider)).getAllByRole("option").map((option) => option.textContent);
    expect(options[0]).toBe(t.choose.pick);
    expect(options.slice(1)).toEqual([
      `${t.choose.groups.mailbox}: Google Workspace and Gmail`,
      `${t.choose.groups.api}: Postmark`,
      `${t.choose.groups.custom}: Custom SMTP server`,
    ]);
  });

  it("saves a custom server with its fields, its security chosen, its password typed as a secret", async () => {
    const onsave = vi.fn();
    render(EmailView, { view: { kind: "shown", answer: installed }, records: { kind: "shown", answer: byHand }, onsave });
    const user = userEvent.setup();
    await user.selectOptions(screen.getByLabelText(t.choose.provider), "smtp");
    const form = document.querySelector<HTMLFormElement>("form[data-provider='smtp']")!;
    expect(form).toBeTruthy();
    const password = within(form).getByLabelText(`Password (${t.choose.optional})`) as HTMLInputElement;
    expect(password.type).toBe("password");
    expect((within(form).getByLabelText("Port") as HTMLInputElement).value).toBe("587");
    await user.type(within(form).getByLabelText("SMTP host"), "smtp.example.com");
    await user.selectOptions(within(form).getByLabelText("Security"), "implicit");
    await user.clear(within(form).getByLabelText("Port"));
    await user.type(within(form).getByLabelText("Port"), "465");
    await user.type(within(form).getByLabelText(`Username (${t.choose.optional})`), "hub@example.com");
    await user.type(password, "s3cret");
    await user.click(within(form).getByRole("button", { name: t.choose.save }));
    expect(onsave).toHaveBeenCalledWith({
      provider: "smtp",
      credentials: { host: "smtp.example.com", port: "465", security: "implicit", username: "hub@example.com", password: "s3cret" },
      from: "Hub <hub@example.com>",
    });
  });

  it("shows where to sign up and make the key, on the provider's own pages", async () => {
    render(EmailView, { view: { kind: "shown", answer: installed }, records: { kind: "loading" }, choosing: "postmark" });
    const create = screen.getByRole("link", { name: /Copy the Server API token/ });
    expect(create.getAttribute("href")).toBe("https://account.postmarkapp.com");
    expect(create.getAttribute("target")).toBe("_blank");
    expect(screen.getByRole("link", { name: /Sign up/ }).getAttribute("href")).toBe("https://account.postmarkapp.com/sign_up");
  });

  it("leaves a secret out of a save when it is left empty, so the one in use is kept", () => {
    expect(saveOf(sending.providers[0]!, { server_token: "  " }, " Hub <hub@example.com> ")).toEqual({
      provider: "postmark",
      credentials: {},
      from: "Hub <hub@example.com>",
    });
  });

  it("sends a test to the address typed", async () => {
    const ontest = vi.fn();
    render(EmailView, { view: { kind: "shown", answer: sending }, records: { kind: "loading" }, ontest });
    const user = userEvent.setup();
    await user.type(screen.getByLabelText(t.test.to), "me@example.org");
    await user.click(screen.getByRole("button", { name: t.test.send }));
    expect(ontest).toHaveBeenCalledWith("me@example.org");
  });

  it("lists the last sends masked, with each failure said", () => {
    render(EmailView, { view: { kind: "shown", answer: sending }, records: { kind: "loading" } });
    expect(screen.getByText(t.sends.today(3, 1))).toBeTruthy();
    expect(screen.getByText("o…@example.net")).toBeTruthy();
    expect(screen.getByText(t.sends.failures.sender_refused)).toBeTruthy();
  });

  it("sets the records it can, after a confirmation that lists each", async () => {
    const onset = vi.fn();
    expect(settable(toSet).map((record) => record.key)).toEqual(["CNAME pm-bounces.example.com", "TXT _dmarc.example.com"]);
    render(EmailView, { view: { kind: "shown", answer: sending }, records: { kind: "shown", answer: toSet }, onset });
    const user = userEvent.setup();
    await user.click(screen.getByRole("button", { name: t.records.set(2) }));
    const dialog = screen.getByRole("dialog");
    expect(within(dialog).getByText("pm-bounces.example.com")).toBeTruthy();
    await user.click(within(dialog).getByRole("button", { name: t.records.confirm.go(2) }));
    expect(onset).toHaveBeenCalledWith(["CNAME pm-bounces.example.com", "TXT _dmarc.example.com"]);
  });

  it("lets staff see everything and change nothing", () => {
    render(EmailView, {
      view: { kind: "shown", answer: staff },
      records: { kind: "shown", answer: { ...toSet, can_set: false, records: toSet.records.map((record) => ({ ...record, settable: false })) } },
    });
    expect(screen.queryByLabelText(t.choose.provider)).toBeNull();
    expect(screen.queryByRole("button", { name: t.test.send })).toBeNull();
    expect(screen.queryByRole("button", { name: /Set .* for me/ })).toBeNull();
    expect(screen.getByText("…4f2a")).toBeTruthy();
  });
});
