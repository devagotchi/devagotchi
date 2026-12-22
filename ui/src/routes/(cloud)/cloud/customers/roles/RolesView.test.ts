import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { authzRoleDelete, authzRoleEdit, authzRoleMake, authzRolesGet } from "../../../../../api/generated/authz.ts";
import { content as t } from "./content.ts";
import { asStaff, finance, held, lead, partial, roles } from "./fixtures.ts";
import RolesView from "./RolesView.svelte";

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

describe("RolesView", () => {
  it("lists every role, built in first, with who holds it and what it allows in plain words by area", async () => {
    render(RolesView, { view: { kind: "shown", roles } });
    const list = screen.getByRole("list", { name: t.title });
    const items = Array.from(list.children) as HTMLElement[];
    expect(items.map((item) => within(item).getByRole("heading", { level: 2 }).textContent)).toEqual(["Admin", "Billing", "Operations", "Read-only", "Support", "Finance", "Support lead"]);
    const support = items[4]!;
    expect(within(support).getByText(t.builtin)).toBeTruthy();
    expect(within(support).getByText(t.holders(1))).toBeTruthy();
    await userEvent.click(within(support).getByText(t.editor.permissions));
    expect(within(support).getByRole("heading", { name: "Support", level: 3 })).toBeTruthy();
    expect(within(support).getByText("Open a customer's space with their consent, for a time.", { exact: false })).toBeTruthy();
    expect(within(support).queryByText("Act as a customer", { exact: false })).toBeNull();
  });

  it("offers no change to a built-in role, and none to a role someone holds but changing it", () => {
    render(RolesView, { view: { kind: "shown", roles }, onedit: vi.fn(), ondelete: vi.fn() });
    expect(screen.queryByRole("button", { name: t.editLabel("Admin") })).toBeNull();
    expect(screen.getByRole("button", { name: t.editLabel(lead.name) })).toBeTruthy();
    expect((screen.getByRole("button", { name: t.removeLabel(lead.name) }) as HTMLButtonElement).disabled).toBe(true);
    expect((screen.getByRole("button", { name: t.removeLabel(finance.name) }) as HTMLButtonElement).disabled).toBe(false);
  });

  it("makes a role from a name and the permissions ticked, never one past the maker's own", async () => {
    const onmake = vi.fn();
    render(RolesView, { view: { kind: "shown", roles: partial }, onmake });
    await userEvent.click(screen.getByRole("button", { name: t.make }));
    const dialog = screen.getByRole("dialog", { name: t.editor.makeTitle });
    await userEvent.type(within(dialog).getByLabelText(t.editor.name, { exact: false }), "Escalations");
    const billing = within(dialog).getByRole("checkbox", { name: "Connect payment providers, refund, change a subscription." }) as HTMLInputElement;
    expect(billing.disabled).toBe(true);
    expect(within(dialog).queryByRole("checkbox", { name: "Act as a customer for a ticket and a reason, for a time, as they see." })).toBeNull();
    await userEvent.click(within(dialog).getByRole("checkbox", { name: "See the customers and their accounts." }));
    await userEvent.click(within(dialog).getByRole("checkbox", { name: "Open a customer's space with their consent, for a time." }));
    await userEvent.click(within(dialog).getByRole("button", { name: t.editor.save }));
    expect(onmake).toHaveBeenCalledWith({ name: "Escalations", description: "", permissions: ["customers:read", "support:access"] });
  });

  it("asks for a permission before it makes a role", async () => {
    const onmake = vi.fn();
    render(RolesView, { view: { kind: "shown", roles }, onmake });
    await userEvent.click(screen.getByRole("button", { name: t.make }));
    const dialog = screen.getByRole("dialog", { name: t.editor.makeTitle });
    await userEvent.type(within(dialog).getByLabelText(t.editor.name, { exact: false }), "Empty");
    await userEvent.click(within(dialog).getByRole("button", { name: t.editor.save }));
    expect(onmake).not.toHaveBeenCalled();
    expect(within(dialog).getByText(t.editor.needsOne)).toBeTruthy();
  });

  it("changes a role of the service's own, its permissions ticked as they are", async () => {
    const onedit = vi.fn();
    render(RolesView, { view: { kind: "shown", roles }, onedit });
    await userEvent.click(screen.getByRole("button", { name: t.editLabel(finance.name) }));
    const dialog = screen.getByRole("dialog", { name: t.editor.editTitle(finance.name) });
    expect((within(dialog).getByRole("checkbox", { name: "See plans, payments, subscriptions and invoices." }) as HTMLInputElement).checked).toBe(true);
    await userEvent.click(within(dialog).getByRole("checkbox", { name: "See the service's measurements: visits, sign-ups, usage." }));
    await userEvent.click(within(dialog).getByRole("button", { name: t.editor.save }));
    expect(onedit).toHaveBeenCalledWith("finance", { name: "Finance", description: "", permissions: ["billing:read"] });
  });

  it("deletes a role nobody holds after asking", async () => {
    const ondelete = vi.fn();
    render(RolesView, { view: { kind: "shown", roles }, ondelete });
    await userEvent.click(screen.getByRole("button", { name: t.removeLabel(finance.name) }));
    const dialog = screen.getByRole("dialog", { name: t.confirm.title(finance.name) });
    await userEvent.click(within(dialog).getByRole("button", { name: t.confirm.yes }));
    expect(ondelete).toHaveBeenCalledWith("finance");
  });

  it("shows staff without roles:manage the roles and nothing to change", () => {
    render(RolesView, { view: { kind: "shown", roles: asStaff } });
    expect(screen.getByText(t.viewOnly.title)).toBeTruthy();
    expect(screen.queryByRole("button", { name: t.make })).toBeNull();
    expect(screen.queryByRole("button", { name: t.editLabel(finance.name) })).toBeNull();
  });

  it("says why a change was refused", () => {
    render(RolesView, { view: { kind: "shown", roles, error: held } });
    expect(screen.getByText(t.refusals.role_held!.title)).toBeTruthy();
    expect(screen.getByText(held.message)).toBeTruthy();
  });

  it("has words for every refusal its endpoints declare", () => {
    for (const endpoint of [authzRolesGet, authzRoleMake, authzRoleEdit, authzRoleDelete]) {
      for (const code of endpoint.refusals) expect(t.refusals[code], `${endpoint.name} ${code}`).toBeTruthy();
    }
  });
});
