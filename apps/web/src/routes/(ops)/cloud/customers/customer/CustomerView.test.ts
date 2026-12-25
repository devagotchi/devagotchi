import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import {
  tenancyCustomerGet,
  tenancyNoteAdd,
  tenancyNoteDelete,
  tenancyPlanSet,
  tenancyResume,
  tenancySuspend,
  tenancyWelcomeSend,
} from "../../../../../api/generated/tenancy.ts";
import { content as shared } from "../../content.ts";
import { sections } from "../../../sections.ts";
import { content as t } from "./content.ts";
import CustomerView from "./CustomerView.svelte";
import { fixtures } from "./fixtures.ts";
import { signInOf, tenantFrom, welcomeOffered } from "./state.ts";

// jsdom has no showModal(): open and close only set the attribute, as the browser does.
const original = { showModal: HTMLDialogElement.prototype.showModal, close: HTMLDialogElement.prototype.close };
beforeAll(() => {
  HTMLDialogElement.prototype.showModal = function (this: HTMLDialogElement) {
    this.setAttribute("open", "");
  };
  HTMLDialogElement.prototype.close = function (this: HTMLDialogElement) {
    this.removeAttribute("open");
  };
});
afterAll(() => {
  HTMLDialogElement.prototype.showModal = original.showModal;
  HTMLDialogElement.prototype.close = original.close;
});

const title = () => screen.getByRole("heading", { level: 1 }).textContent;

describe("CustomerView", () => {
  it("asks for a customer when none is named, and reads one", () => {
    const { unmount } = render(CustomerView, { view: { kind: "asking" } });
    expect(screen.getByText(t.asking.title)).toBeTruthy();
    expect(screen.getByRole("link", { name: t.asking.action }).getAttribute("href")).toBe(t.paths.accounts);
    expect(title()).toBe(t.title);
    unmount();
    render(CustomerView, { view: { kind: "loading", tenant: fixtures.added.customer.tenant } });
    expect(screen.getByRole("status").textContent).toBe(t.loading);
    expect(tenantFrom(`?tenant=${fixtures.added.customer.tenant}`)).toBe(fixtures.added.customer.tenant);
    expect(tenantFrom("?tenant=%20")).toBeUndefined();
  });

  it("names a customer added directly, says they cannot sign in until their welcome link, and how they came in", () => {
    render(CustomerView, { view: { kind: "shown", answer: fixtures.added } });
    expect(title()).toBe("Grace Hopper");
    expect(screen.getByText(t.signIn.welcome(t.day(fixtures.added.welcome_until as number)))).toBeTruthy();
    expect(screen.getByText("grace@example.com")).toBeTruthy();
    expect(screen.getByText("quiet-river-42.hub.example.org")).toBeTruthy();
    expect(screen.getByText(t.who.kinds.random as string)).toBeTruthy();
    expect(screen.getByText("Grace, this one is for you.")).toBeTruthy();
    expect(screen.getByText("50% off for your first 3 months")).toBeTruthy();
    expect(screen.getAllByText(t.events["tenant.admitted"] as string).length).toBeGreaterThan(0);
    expect(screen.getByText(t.machines.empty)).toBeTruthy();
    expect(screen.getByText(t.apps.empty)).toBeTruthy();
    expect(screen.getByText(t.notes.empty)).toBeTruthy();
    expect(screen.getByRole("button", { name: t.actions.welcome })).toBeTruthy();
  });

  it("says what happened in words, never a step's code", () => {
    render(CustomerView, { view: { kind: "shown", answer: fixtures.added } });
    expect(screen.getByText(t.events["tenant.created"] as string)).toBeTruthy();
    expect(screen.getByText(t.details.provisioned as string)).toBeTruthy();
    expect(screen.getByText(t.events["identity.linked"] as string)).toBeTruthy();
    expect(screen.getByText(t.details.email as string)).toBeTruthy();
    expect(screen.queryByText("tenant.created")).toBeNull();
    expect(screen.queryByText("identity.linked")).toBeNull();
  });

  it("shows an active customer's machines, apps, use against the plan, history with who, and notes", () => {
    render(CustomerView, { view: { kind: "shown", answer: fixtures.active, usage: fixtures.usage } });
    expect(title()).toBe("Sam Rivera");
    expect(within(screen.getByRole("list", { name: t.machines.title })).getByText("lab-pc")).toBeTruthy();
    expect(within(screen.getByRole("list", { name: t.apps.title })).getByText("Claude")).toBeTruthy();
    expect(screen.getByRole("meter", { name: t.plan.limit("machines") }).getAttribute("aria-valuetext")).toBe(t.plan.used(1, 5));
    expect(screen.getByText(t.plan.unlimited(1))).toBeTruthy();
    expect(screen.getByText(t.plan.calls(30, 1284), { exact: false })).toBeTruthy();
    const history = screen.getByRole("list", { name: t.plan.history });
    expect(within(history).getByText("pro, comped for friends until 2027-03-01")).toBeTruthy();
    expect(within(history).getAllByText(t.by("Jesse"), { exact: false }).length).toBeGreaterThan(0);
    expect(screen.getByText(t.signIn.provider(["google (sam@example.com)"]))).toBeTruthy();
    const notes = screen.getByRole("list", { name: t.notes.label });
    expect(within(notes).getAllByRole("listitem")).toHaveLength(2);
    // Only the viewer's own note can be deleted.
    expect(within(notes).getAllByRole("button", { name: /^Delete/ })).toHaveLength(1);
    expect(screen.queryByRole("button", { name: t.actions.welcome })).toBeNull();
    expect(screen.getByRole("button", { name: t.actions.suspend })).toBeTruthy();
  });

  it("suspends with a reason, after asking", async () => {
    const onsuspend = vi.fn();
    render(CustomerView, { view: { kind: "shown", answer: fixtures.active }, onsuspend });
    await userEvent.click(screen.getByRole("button", { name: t.actions.suspend }));
    const dialog = screen.getByRole("dialog", { name: t.suspend.title("Sam Rivera") });
    await userEvent.type(within(dialog).getByLabelText(t.suspend.reason), " an unpaid invoice ");
    await userEvent.click(within(dialog).getByRole("button", { name: t.suspend.confirm }));
    expect(onsuspend).toHaveBeenCalledWith("an unpaid invoice");
  });

  it("says a space is suspended and since when, and resumes it", async () => {
    const onresume = vi.fn();
    render(CustomerView, { view: { kind: "shown", answer: fixtures.suspended }, onresume });
    expect(screen.getByText(t.suspended.title)).toBeTruthy();
    expect(screen.getByText(t.suspended.body(t.time(fixtures.suspended.customer.suspended_at as number)))).toBeTruthy();
    expect(screen.getByText(t.status.suspended)).toBeTruthy();
    expect(screen.queryByRole("button", { name: t.actions.suspend })).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: t.actions.resume }));
    expect(onresume).toHaveBeenCalledOnce();
    expect(screen.getByText(t.machines.seen(t.time(fixtures.suspended.machines[0]?.last_seen as number)), { exact: false })).toBeTruthy();
  });

  it("changes the plan with the console's choices", async () => {
    const onplan = vi.fn();
    render(CustomerView, { view: { kind: "shown", answer: fixtures.active }, onplan });
    await userEvent.click(screen.getByRole("button", { name: t.actions.plan }));
    const dialog = within(screen.getByRole("dialog", { name: shared.plan.title("Sam Rivera") }));
    await userEvent.selectOptions(dialog.getByRole("combobox", { name: shared.plan.basis }), "paid");
    await userEvent.click(screen.getByRole("button", { name: shared.plan.save }));
    expect(onplan).toHaveBeenCalledWith({ tenant: fixtures.active.customer.tenant, plan: "pro", basis: "paid", cohort: "friends", ends: "", note: "Early-access pilot" });
  });

  it("sends a welcome again for the days chosen, and shows the fresh link once", async () => {
    const onwelcome = vi.fn();
    const { unmount } = render(CustomerView, { view: { kind: "shown", answer: fixtures.added }, onwelcome });
    await userEvent.click(screen.getByRole("button", { name: t.actions.welcome }));
    const dialog = within(screen.getByRole("dialog", { name: t.welcome.title("Grace Hopper") }));
    expect(dialog.getByText(t.welcome.handOver)).toBeTruthy();
    await userEvent.selectOptions(dialog.getByRole("combobox", { name: t.welcome.days }), "30");
    await userEvent.click(screen.getByRole("button", { name: t.welcome.send }));
    expect(onwelcome).toHaveBeenCalledWith(30);
    unmount();
    render(CustomerView, { view: { kind: "shown", answer: fixtures.added, sent: fixtures.sent } });
    expect(screen.getByText(t.sent.handOver)).toBeTruthy();
    expect(screen.getByText(fixtures.sent.link)).toBeTruthy();
    expect(screen.queryByRole("button", { name: t.actions.welcome })).toBeNull();
  });

  it("adds a note and deletes one's own", async () => {
    const onnote = vi.fn();
    const ondelete = vi.fn();
    render(CustomerView, { view: { kind: "shown", answer: fixtures.active }, onnote, ondelete });
    await userEvent.type(screen.getByLabelText(t.notes.field), "  Wants an invoice in euros. ");
    await userEvent.click(screen.getByRole("button", { name: t.notes.add }));
    expect(onnote).toHaveBeenCalledWith("Wants an invoice in euros.");
    const own = fixtures.active.notes[0];
    await userEvent.click(screen.getByRole("button", { name: t.notes.deleteLabel(t.time(own?.at as number)) }));
    expect(ondelete).toHaveBeenCalledWith(own?.id);
  });

  it("tells staff who only read that they see it, and offers them no change", () => {
    render(CustomerView, { view: { kind: "shown", answer: fixtures.viewOnly } });
    expect(screen.getByText(t.viewOnly.title)).toBeTruthy();
    for (const name of [t.actions.suspend, t.actions.plan, t.actions.welcome, t.notes.add]) {
      expect(screen.queryByRole("button", { name })).toBeNull();
    }
    expect(screen.queryByRole("button", { name: /^Delete/ })).toBeNull();
    expect(screen.queryByLabelText(t.notes.field)).toBeNull();
  });

  it("says how a customer signs in, whatever their account holds", () => {
    expect(signInOf(fixtures.added)).toEqual({ kind: "welcome", until: fixtures.added.welcome_until });
    expect(signInOf({ ...fixtures.added, welcome_until: null })).toEqual({ kind: "lapsed" });
    expect(signInOf({ ...fixtures.added, password: true })).toEqual({ kind: "password" });
    expect(signInOf({ ...fixtures.active, passkeys: 1 })).toEqual({ kind: "passkey" });
    expect(signInOf(fixtures.unsecured)).toEqual({ kind: "unsecured" });
    expect(welcomeOffered(fixtures.added)).toBe(true);
    expect(welcomeOffered({ ...fixtures.added, password: true })).toBe(false);
    expect(welcomeOffered({ ...fixtures.added, customer: { ...fixtures.added.customer, suspended_at: 1 } })).toBe(false);
    render(CustomerView, { view: { kind: "shown", answer: fixtures.unsecured } });
    expect(screen.getByText(t.signIn.unsecured)).toBeTruthy();
    expect(title()).toBe(fixtures.unsecured.customer.tenant);
  });

  it("shows a refusal of the page with what to do next, and keeps the page when a change is refused", async () => {
    const onnext = vi.fn();
    const onretry = vi.fn();
    const { unmount } = render(CustomerView, { view: { kind: "refused", tenant: "t-x", error: fixtures.readRefused }, onnext });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(t.refusals.not_permitted?.title);
    await userEvent.click(within(alert).getByRole("button", { name: t.refusals.not_permitted?.action }));
    expect(onnext).toHaveBeenCalledWith("/cloud");
    unmount();
    render(CustomerView, { view: { kind: "shown", answer: fixtures.active, error: fixtures.ownSpace }, onretry });
    expect(screen.getByRole("alert").textContent).toContain(t.refusals.own_space?.title);
    await userEvent.click(screen.getByRole("button", { name: t.refusals.own_space?.action }));
    expect(onretry).toHaveBeenCalled();
    expect(title()).toBe("Sam Rivera");
  });

  it("has words for every refusal its endpoints declare, and its place among Customers' pages", () => {
    for (const endpoint of [tenancyCustomerGet, tenancySuspend, tenancyResume, tenancyWelcomeSend, tenancyNoteAdd, tenancyNoteDelete, tenancyPlanSet]) {
      for (const code of endpoint.refusals) expect(t.refusals[code], `${endpoint.name}: ${code}`).toBeTruthy();
    }
    const customers = sections.find((section) => section.folder === "customers");
    expect(customers?.pages.find((page) => page.folder === "customer")?.href).toBe(t.paths.customer);
  });
});
