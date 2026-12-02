import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { identityAppEnd, identityAppScopesSet, identityAppsList } from "../../../api/generated/identity.ts";
import AppsView from "./AppsView.svelte";
import { content } from "./content.ts";
import { apps, claude, gone, none, signedOut, terminal, turnedOn, unavailable } from "./fixtures.ts";
import { meta } from "./meta.ts";

describe("AppsView", () => {
  it("says it is reading the apps", () => {
    render(AppsView, { view: { kind: "loading" } });
    expect(screen.getByRole("status").textContent).toBe(content.loading);
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(content.title);
  });

  it("shows each app with its switches, when it was active and when its session ends", () => {
    render(AppsView, { view: { kind: "shown", apps } });
    expect(screen.getByRole("heading", { name: claude.name })).toBeTruthy();
    expect(screen.getByText(content.ends(content.time(claude.session_ends_at as string)))).toBeTruthy();
    expect(screen.getByText(content.active(content.time(terminal.active_at)))).toBeTruthy();
    expect(screen.getByText(content.noEnd)).toBeTruthy();
    const group = screen.getByRole("group", { name: content.switches(claude.name) });
    const boxes = within(group).getAllByRole("checkbox") as HTMLInputElement[];
    expect(boxes.map((box) => box.checked)).toEqual(claude.switches.map((each) => each.on));
    for (const box of boxes) {
      expect(document.getElementById(box.getAttribute("aria-describedby") ?? "")?.getAttribute("role")).toBe("tooltip");
    }
  });

  it("turns a switch on with every other switch as it was", async () => {
    const onswitch = vi.fn();
    render(AppsView, { view: { kind: "shown", apps }, onswitch });
    const group = screen.getByRole("group", { name: content.switches(claude.name) });
    await userEvent.click(within(group).getByRole("checkbox", { name: "Read and change files on your machines" }));
    expect(onswitch).toHaveBeenCalledWith(claude.id, ["machines.run", "machines.files", "machines.manage", "agenticff", "approvals"]);
  });

  it("turns a switch off, leaving the others on", async () => {
    const onswitch = vi.fn();
    render(AppsView, { view: { kind: "shown", apps }, onswitch });
    const group = screen.getByRole("group", { name: content.switches(claude.name) });
    await userEvent.click(within(group).getByRole("checkbox", { name: "Ask you to approve risky steps" }));
    expect(onswitch).toHaveBeenCalledWith(claude.id, ["machines.run", "machines.manage", "agenticff"]);
  });

  it("ends an app's session", async () => {
    const onend = vi.fn();
    render(AppsView, { view: { kind: "shown", apps }, onend });
    await userEvent.click(screen.getByRole("button", { name: content.endLabel(terminal.name) }));
    expect(onend).toHaveBeenCalledWith(terminal.id);
  });

  it("holds an app's controls while its change is saved", () => {
    render(AppsView, { view: { kind: "shown", apps, saving: claude.id } });
    expect(screen.getByRole("status").textContent).toBe(content.saving);
    const group = screen.getByRole("group", { name: content.switches(claude.name) });
    for (const box of within(group).getAllByRole("checkbox") as HTMLInputElement[]) expect(box.disabled).toBe(true);
  });

  it("shows what a change recorded", () => {
    render(AppsView, { view: { kind: "shown", apps: turnedOn.apps, recorded: turnedOn.recorded } });
    expect(screen.getByRole("status").textContent).toContain(turnedOn.recorded);
  });

  it("says when a change was not made, and reads the apps again", async () => {
    const onretry = vi.fn();
    render(AppsView, { view: { kind: "shown", apps, error: gone }, onretry });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(content.refusals.app_not_found?.title);
    await userEvent.click(within(alert).getByRole("button", { name: content.refusals.app_not_found?.action }));
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("says when no app is connected and where to connect one", () => {
    render(AppsView, { view: { kind: "shown", apps: none } });
    expect(screen.getByText(content.empty.title)).toBeTruthy();
    expect(screen.getByRole("link", { name: content.empty.next }).getAttribute("href")).toBe(content.paths.connect);
  });

  it("sends someone signed out to sign in", async () => {
    const onnext = vi.fn();
    render(AppsView, { view: { kind: "refused", error: signedOut }, onnext });
    await userEvent.click(screen.getByRole("button", { name: content.refusals.sign_in_required?.action }));
    expect(onnext).toHaveBeenCalledWith(signedOut.next);
  });

  it("reads out a next that is words, and offers to try again", async () => {
    const onretry = vi.fn();
    render(AppsView, { view: { kind: "refused", error: unavailable }, onretry });
    expect(screen.getByRole("alert").textContent).toContain(unavailable.next);
    await userEvent.click(screen.getByRole("button", { name: content.refusals.issuer_unavailable?.action }));
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("has words for every refusal the three endpoints declare", () => {
    for (const code of [...identityAppsList.refusals, ...identityAppScopesSet.refusals, ...identityAppEnd.refusals]) {
      expect(content.refusals[code], code).toBeTruthy();
    }
  });

  it("is a domain of the navigation", () => {
    expect(meta.label).toBeTruthy();
  });
});
