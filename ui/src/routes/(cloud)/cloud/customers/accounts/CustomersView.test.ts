import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { tenancyAdmit, tenancyConsoleGet, tenancyPlanSet } from "../../../../../api/generated/tenancy.ts";
import { content } from "../../content.ts";
import { asStaff, comped, console, empty, notPermitted, notFound, waiting } from "../../fixtures.ts";
import { customerHref } from "../../state.ts";
import { sections } from "../../../sections.ts";
import CustomersView from "./CustomersView.svelte";

const t = content.customers;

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

describe("CustomersView", () => {
  it("says it is reading the console", () => {
    render(CustomersView, { view: { kind: "loading" } });
    expect(screen.getByRole("status").textContent).toBe(content.loading);
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(t.title);
  });

  it("lists every customer: who waits, who is in, their plan and how it is held", () => {
    render(CustomersView, { view: { kind: "shown", console } });
    const table = screen.getByRole("table", { name: t.caption });
    const [, first, second] = within(table).getAllByRole("row").map((row) => row.textContent ?? "");
    expect(first).toContain(waiting.tenant);
    expect(first).toContain(t.waiting);
    expect(first).toContain(t.notSecured);
    expect(first).toContain(t.madeBy("Claude"));
    expect(second).toContain(t.in);
    expect(second).toContain("Pro");
    expect(second).toContain(t.basis.comped);
    expect(second).toContain(t.cohort("friends"));
    expect(second).toContain(t.until(content.time(comped.ends_at as number)));
    const header = screen.getByRole("banner");
    expect(within(header).getByText(t.count(2))).toBeTruthy();
    expect(within(header).getByText(content.signups.waiting(1))).toBeTruthy();
    // Who gets in is Sign-ups' to set.
    expect(screen.queryByRole("group", { name: content.signUpChoice.label })).toBeNull();
  });

  it("opens each customer's page from their name, and says whose space is suspended", () => {
    const suspended = { ...comped, suspended_at: 1797000000 };
    render(CustomersView, { view: { kind: "shown", console: { ...console, customers: [waiting, suspended] } } });
    expect(screen.getByRole("link", { name: "Grace Hopper" }).getAttribute("href")).toBe(customerHref(waiting.tenant));
    expect(customerHref(waiting.tenant)).toBe(`/cloud/customers/customer?tenant=${waiting.tenant}`);
    const table = screen.getByRole("table", { name: t.caption });
    const [, first, second] = within(table).getAllByRole("row").map((row) => row.textContent ?? "");
    expect(first).not.toContain(t.suspended);
    expect(second).toContain(t.suspended);
  });

  it("admits a waiting customer without overriding their assigned plan", async () => {
    const onadmit = vi.fn();
    render(CustomersView, { view: { kind: "shown", console }, onadmit });
    await userEvent.click(screen.getByRole("button", { name: t.letInLabel(waiting.tenant) }));
    expect(onadmit).toHaveBeenCalledWith(waiting.tenant);
    expect(screen.queryByRole("button", { name: t.letInLabel(comped.tenant) })).toBeNull();
  });

  it("comps a customer on a plan for a cohort until a day", async () => {
    const onplan = vi.fn();
    render(CustomersView, { view: { kind: "shown", console }, onplan });
    await userEvent.click(screen.getByRole("button", { name: t.changeLabel(waiting.tenant) }));
    const dialog = screen.getByRole("dialog", { name: content.plan.title(waiting.tenant) });
    await userEvent.selectOptions(within(dialog).getByRole("combobox", { name: content.plan.plan }), "pro");
    await userEvent.selectOptions(within(dialog).getByRole("combobox", { name: content.plan.basis }), "comped");
    await userEvent.type(within(dialog).getByLabelText(content.plan.cohort), " family ");
    await userEvent.type(within(dialog).getByLabelText(content.plan.ends), "2027-03-31");
    await userEvent.click(screen.getByRole("button", { name: content.plan.save }));
    expect(onplan).toHaveBeenCalledWith({ tenant: waiting.tenant, plan: "pro", basis: "comped", cohort: "family", ends: "2027-03-31", note: "" });
  });

  it("preserves an existing grant's expiry and note when editing its cohort", async () => {
    const onplan = vi.fn();
    render(CustomersView, { view: { kind: "shown", console }, onplan });
    await userEvent.click(screen.getByRole("button", { name: t.changeLabel(comped.tenant) }));
    const dialog = within(screen.getByRole("dialog", { name: content.plan.title(comped.tenant) }));
    await userEvent.clear(dialog.getByLabelText(content.plan.cohort));
    await userEvent.type(dialog.getByLabelText(content.plan.cohort), "founders");
    await userEvent.click(screen.getByRole("button", { name: content.plan.save }));
    expect(onplan).toHaveBeenCalledWith({ tenant: comped.tenant, plan: "pro", basis: "comped", cohort: "founders", ends: "2027-01-31", note: "Early-access pilot" });
  });

  it("tells staff they only see it, and offers them no change", () => {
    render(CustomersView, { view: { kind: "shown", console: asStaff } });
    expect(screen.getByText(content.staffOnly.title)).toBeTruthy();
    expect(screen.getByText(content.staffOnly.needs("customers:manage"))).toBeTruthy();
    expect(screen.queryByRole("button", { name: t.letInLabel(waiting.tenant) })).toBeNull();
    expect(screen.queryByRole("button", { name: t.changeLabel(comped.tenant) })).toBeNull();
  });

  it("says nobody has joined yet", () => {
    render(CustomersView, { view: { kind: "shown", console: empty } });
    expect(screen.getByText(t.empty.title)).toBeTruthy();
    expect(screen.getByText(t.count(0))).toBeTruthy();
  });

  it("shows a refusal with what to do next", async () => {
    const onnext = vi.fn();
    render(CustomersView, { view: { kind: "refused", error: notFound }, onnext });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(content.refusals.not_found?.title);
    await userEvent.click(within(alert).getByRole("button", { name: content.refusals.not_found?.action }));
    expect(onnext).toHaveBeenCalledWith("/");
  });

  it("says the role does not include a change and keeps the console", async () => {
    const onretry = vi.fn();
    render(CustomersView, { view: { kind: "shown", console: asStaff, error: notPermitted }, onretry });
    expect(screen.getByRole("alert").textContent).toContain(content.refusals.not_permitted?.title);
    expect(screen.getByRole("table", { name: t.caption })).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.refusals.not_permitted?.action }));
    expect(onretry).toHaveBeenCalled();
  });

  it("has words for every refusal the console's endpoints declare, and a place in the navigation", () => {
    for (const endpoint of [tenancyConsoleGet, tenancyAdmit, tenancyPlanSet]) {
      for (const code of endpoint.refusals) expect(content.refusals[code], code).toBeTruthy();
    }
    expect(sections.find((section) => section.folder === "customers")?.pages.map((page) => page.folder)).toEqual(["accounts", "customer", "add", "staff", "roles"]);
  });
});
