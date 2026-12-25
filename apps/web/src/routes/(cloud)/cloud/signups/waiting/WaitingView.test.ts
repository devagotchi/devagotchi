import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { tenancyAdmit, tenancySignUpSet } from "../../../../../api/generated/tenancy.ts";
import { content } from "../../content.ts";
import { asStaff, comped, console, empty, notFound, notPermitted, waiting } from "../../fixtures.ts";
import WaitingView from "./WaitingView.svelte";

const t = content.signups;

describe("WaitingView", () => {
  it("names the page, with how many wait and the rule for who gets in", () => {
    render(WaitingView, { view: { kind: "shown", console } });
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(t.title);
    const header = screen.getByRole("banner");
    expect(within(header).getByText(t.waiting(1))).toBeTruthy();
    expect(within(header).getByText(content.signUp.early_access as string)).toBeTruthy();
  });

  it("leads to the rule as the flag it is, for someone the one answer opens Settings › Flags to", () => {
    const { unmount } = render(WaitingView, { view: { kind: "shown", console }, flags: true });
    expect(screen.getByRole("link", { name: t.asFlag }).getAttribute("href")).toBe(content.paths.signUpFlag);
    unmount();
    render(WaitingView, { view: { kind: "shown", console } });
    expect(screen.queryByRole("link", { name: t.asFlag })).toBeNull();
  });

  it("lists only those waiting, by who they are and where they came from, and lets one in", async () => {
    const onadmit = vi.fn();
    render(WaitingView, { view: { kind: "shown", console }, onadmit });
    const table = screen.getByRole("table", { name: t.caption });
    // Their name, username and email, as the engine gives them to staff who may read customers.
    expect(within(table).getByText(waiting.name as string)).toBeTruthy();
    expect(within(table).getByText(`${content.person.username(waiting.username as string)} · ${waiting.email}`)).toBeTruthy();
    expect(within(table).getByText(waiting.tenant)).toBeTruthy();
    expect(within(table).getByText(waiting.hosts[0] as string)).toBeTruthy();
    expect(within(table).getByText("Claude")).toBeTruthy();
    expect(within(table).queryByText(comped.hosts[0] as string)).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: content.customers.letInLabel(waiting.tenant) }));
    expect(onadmit).toHaveBeenCalledWith(waiting.tenant);
  });

  it("names a button by the words it shows, while it works too (WCAG 2.5.3)", () => {
    render(WaitingView, { view: { kind: "shown", console, busy: waiting.tenant } });
    const button = screen.getByRole("button", { name: content.customers.lettingLabel(waiting.tenant) });
    expect(button.getAttribute("aria-label")?.startsWith(button.textContent?.trim() ?? "-")).toBe(true);
  });

  it("sets who gets in, the rule in force pressed", async () => {
    const onsignup = vi.fn();
    render(WaitingView, { view: { kind: "shown", console }, onsignup });
    const rule = screen.getByRole("group", { name: t.rule });
    expect(within(rule).getByRole("button", { name: content.signUpChoice.early_access }).getAttribute("aria-pressed")).toBe("true");
    await userEvent.click(within(rule).getByRole("button", { name: content.signUpChoice.open }));
    expect(onsignup).toHaveBeenCalledWith("open");
  });

  it("offers all four rules in plain words, nobody among them, the one in force pressed", async () => {
    const onsignup = vi.fn();
    render(WaitingView, { view: { kind: "shown", console: { ...console, sign_up: "none" } }, onsignup });
    const rule = screen.getByRole("group", { name: t.rule });
    const choices = within(rule).getAllByRole("button").map((button) => button.textContent?.trim());
    expect(choices).toEqual(content.signUpRules.map((mode) => content.signUpChoice[mode]));
    expect(within(rule).getByRole("button", { name: content.signUpChoice.none }).getAttribute("aria-pressed")).toBe("true");
    // The badge and the words say the rule in force, never its raw word.
    expect(within(screen.getByRole("banner")).getByText(content.signUp.none as string)).toBeTruthy();
    expect(screen.getByText(content.signUpMeans.none as string)).toBeTruthy();
    expect(screen.queryByText("none")).toBeNull();
    await userEvent.click(within(rule).getByRole("button", { name: content.signUpChoice.closed }));
    expect(onsignup).toHaveBeenCalledWith("closed");
  });

  it("says when nobody waits", () => {
    render(WaitingView, { view: { kind: "shown", console: empty } });
    expect(screen.getByText(t.empty.title)).toBeTruthy();
    expect(within(screen.getByRole("banner")).getByText(t.none)).toBeTruthy();
  });

  it("shows staff the list without the ways to change it", () => {
    render(WaitingView, { view: { kind: "shown", console: asStaff } });
    expect(screen.getByText(content.staffOnly.title)).toBeTruthy();
    expect(screen.queryByRole("group", { name: t.rule })).toBeNull();
    expect(screen.queryByRole("button", { name: content.customers.letInLabel(waiting.tenant) })).toBeNull();
  });

  it("says why a change was refused, and a refused page", () => {
    const { unmount } = render(WaitingView, { view: { kind: "shown", console, error: notPermitted } });
    expect(screen.getByText(notPermitted.message)).toBeTruthy();
    unmount();
    render(WaitingView, { view: { kind: "refused", error: notFound } });
    expect(screen.getByText(notFound.message)).toBeTruthy();
  });

  it("lets in and sets the rule through the engine's endpoints", () => {
    expect(tenancyAdmit.path).toBe("/api/v1/tenancy/admit");
    expect(tenancySignUpSet.method).toBe("POST");
  });
});
