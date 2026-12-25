import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { identityConsentGet } from "../../../../api/generated/identity.ts";
import ApproveView from "./ApproveView.svelte";
import { content } from "./content.ts";
import { answer, newAccount, signedOut, toApp, unavailable, unknownApp } from "./fixtures.ts";

/** The form's fields as the browser would post them now, the pressed button aside. */
function posted(form: HTMLFormElement): [string, string][] {
  return [...new FormData(form).entries()].map(([name, value]) => [name, String(value)]);
}

describe("ApproveView", () => {
  it("says it is reading the request", () => {
    render(ApproveView, { view: { kind: "loading" } });
    expect(screen.getByRole("status").textContent).toBe(content.loading);
  });

  it("asks to connect the app as the person, and where it sends them back", () => {
    render(ApproveView, { view: { kind: "ready", answer } });
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(content.heading("Claude"));
    expect(screen.getByText(content.intro("Claude", "Sam"))).toBeTruthy();
    expect(screen.getByText(content.sendsBack(answer.origin))).toBeTruthy();
    expect(screen.queryByText(content.newAccountNote)).toBeNull();
  });

  it("posts the checked request, the shown switches, every switch left on and the default length", () => {
    const { container } = render(ApproveView, { view: { kind: "ready", answer } });
    const form = container.querySelector("form") as HTMLFormElement;
    expect(form.getAttribute("method")).toBe("post");
    expect(form.getAttribute("action")).toBe(answer.form.action);
    const fields = posted(form);
    for (const hidden of answer.form.hidden) expect(fields).toContainEqual([hidden.name, hidden.value]);
    expect(fields).toContainEqual(["switches", "1"]);
    for (const scope of answer.scopes) expect(fields).toContainEqual([scope.field, "on"]);
    expect(fields).toContainEqual([answer.session_hours.field, "8"]);
  });

  it("leaves a switch the person turns off out of the form, and takes the length they choose", async () => {
    const { container } = render(ApproveView, { view: { kind: "ready", answer } });
    const files = screen.getByRole("checkbox", { name: "Read and change files on your machines" });
    await userEvent.click(files);
    await userEvent.click(screen.getByRole("radio", { name: content.session.hours(1) }));
    const fields = posted(container.querySelector("form") as HTMLFormElement);
    expect(fields).not.toContainEqual(["allow.machines.files", "on"]);
    expect(fields).toContainEqual(["allow.machines.run", "on"]);
    expect(fields).toContainEqual(["session_hours", "1"]);
  });

  it("offers one switch per scope asked, with its tooltip, and one length per length offered", () => {
    render(ApproveView, { view: { kind: "ready", answer: newAccount } });
    const group = screen.getByRole("group", { name: content.switches.legend("Cursor") });
    const boxes = within(group).getAllByRole("checkbox");
    expect(boxes.map((box) => box.getAttribute("name"))).toEqual(["allow.machines.files", "allow.approvals"]);
    for (const box of boxes) {
      const tip = document.getElementById(box.getAttribute("aria-describedby") ?? "");
      expect(tip?.getAttribute("role")).toBe("tooltip");
    }
    expect(screen.getAllByRole("radio")).toHaveLength(answer.session_hours.offered.length);
  });

  it("sends Connect and Cancel as the decision the hub reads, even once the buttons are disabled", () => {
    const sending = vi.fn();
    const { container } = render(ApproveView, { view: { kind: "ready", answer }, onsending: sending });
    const form = container.querySelector("form") as HTMLFormElement;
    form.addEventListener("submit", (event) => event.preventDefault());
    const connect = screen.getByRole("button", { name: content.approve });
    const cancel = screen.getByRole("button", { name: content.deny });
    // Not on the buttons: the browser leaves a disabled button out of what it posts.
    expect([connect.getAttribute("type"), connect.getAttribute("name")]).toEqual(["submit", null]);
    expect(posted(form)).toContainEqual([answer.form.decision, ""]);
    form.requestSubmit(connect);
    expect(posted(form)).toContainEqual([answer.form.decision, answer.form.approve]);
    form.requestSubmit(cancel);
    expect(posted(form)).toContainEqual([answer.form.decision, answer.form.deny]);
    expect(sending).toHaveBeenCalledTimes(2);
  });

  it("opens what the app can never do in a popover", async () => {
    render(ApproveView, { view: { kind: "ready", answer } });
    await userEvent.click(screen.getByRole("button", { name: content.never.label }));
    const panel = screen.getByRole("dialog", { name: content.never.title });
    for (const line of answer.never) expect(within(panel).getByText(line)).toBeTruthy();
  });

  it("tells someone with no account that Connect makes one, and where to sign in instead", () => {
    render(ApproveView, { view: { kind: "ready", answer: newAccount } });
    expect(screen.getByText(content.intro("Cursor", content.newAccount))).toBeTruthy();
    expect(screen.getByText(content.newAccountNote)).toBeTruthy();
    expect(screen.getByRole("link", { name: content.signIn }).getAttribute("href")).toBe(newAccount.sign_in);
  });

  it("says it is connecting once the form is sent", () => {
    render(ApproveView, { view: { kind: "ready", answer, sending: true } });
    expect(screen.getByRole("button", { name: content.sending }).getAttribute("aria-busy")).toBe("true");
    expect((screen.getByRole("button", { name: content.deny }) as HTMLButtonElement).disabled).toBe(true);
  });

  it("sends someone signed out to sign in", async () => {
    const onnext = vi.fn();
    render(ApproveView, { view: { kind: "refused", error: signedOut }, onnext });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(content.refusals.sign_in_required?.title);
    await userEvent.click(within(alert).getByRole("button", { name: content.refusals.sign_in_required?.action }));
    expect(onnext).toHaveBeenCalledWith(signedOut.next);
  });

  it("takes a refusal the app may hear back to the app", () => {
    render(ApproveView, { view: { kind: "refused", error: toApp } });
    expect(screen.getByRole("link", { name: content.backToApp }).getAttribute("href")).toBe(toApp.next);
  });

  it("reads out a next that is words, and offers to try again", async () => {
    const onretry = vi.fn();
    render(ApproveView, { view: { kind: "refused", error: unknownApp }, onretry });
    expect(screen.getByRole("alert").textContent).toContain(unknownApp.next);
    render(ApproveView, { view: { kind: "refused", error: unavailable }, onretry });
    await userEvent.click(screen.getByRole("button", { name: content.refusals.issuer_unavailable?.action }));
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("has words for every refusal the endpoint declares", () => {
    for (const code of identityConsentGet.refusals) expect(content.refusals[code], code).toBeTruthy();
  });
});
