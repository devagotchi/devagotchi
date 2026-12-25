import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { identityFieldsGet, identityFieldsSet } from "../../../../../api/generated/identity.ts";
import { content as t } from "./content.ts";
import FieldsView from "./FieldsView.svelte";
import { fixtures } from "./fixtures.ts";
import { asksWith, changesOf, formOf } from "./state.ts";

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

const select = (field: string, row: string) => screen.getByRole<HTMLSelectElement>("combobox", { name: t.table.cellLabel(field, row) });

describe("FieldsView", () => {
  it("shows the fields by kind of account, each cell a choice, a locked cell what it holds and why", () => {
    render(FieldsView, { view: { kind: "shown", answer: fixtures.defaults } });
    for (const name of [t.rows.customers, t.rows.plan("Free"), t.rows.plan("Pro"), t.rows.staff]) {
      expect(screen.getByRole("columnheader", { name })).toBeTruthy();
    }
    expect(select("First name", "Customers").value).toBe("required");
    // A plan's cell starts as every customer's.
    const onPro = select("Age", "Customers on Pro");
    expect(onPro.value).toBe("");
    expect(within(onPro).getByRole("option", { name: t.asCustomers(t.asks.required!) })).toBeTruthy();
    // Locked: no choice, and why under the field's name.
    expect(screen.queryByRole("combobox", { name: t.table.cellLabel("Email", "Customers") })).toBeNull();
    expect(screen.queryByRole("combobox", { name: t.table.cellLabel("Username", "Staff") })).toBeNull();
    expect(screen.queryByRole("combobox", { name: t.table.cellLabel("Age", "Staff") })).toBeNull();
    expect(screen.getByText(t.why.sign_in!)).toBeTruthy();
    expect(screen.getByText(t.why.both_sign_in!)).toBeTruthy();
    expect(screen.getByText(t.why.staff_no_age!)).toBeTruthy();
    expect(screen.getAllByText(t.table.locked).length).toBe(9);
    expect(screen.getByText(t.history.empty)).toBeTruthy();
  });

  it("reviews the changes before saving them, and sends only what changed", async () => {
    const onsave = vi.fn();
    render(FieldsView, { view: { kind: "shown", answer: fixtures.defaults }, onsave });
    const review = screen.getByRole("button", { name: t.actions.review });
    expect(review.hasAttribute("disabled")).toBe(true);
    await userEvent.selectOptions(select("First name", "Customers"), "not_asked");
    await userEvent.selectOptions(select("Age", "Customers on Pro"), "not_asked");
    expect(screen.getByText(t.actions.count(2))).toBeTruthy();
    await userEvent.click(review);
    const changes = screen.getByRole("list", { name: t.confirm.label });
    expect(within(changes).getByText(t.confirm.line("Customers", "First name", "Required", "Not asked"))).toBeTruthy();
    expect(within(changes).getByText(t.confirm.line("Customers on Pro", "Age", t.asEveryCustomer, "Not asked"))).toBeTruthy();
    expect(onsave).not.toHaveBeenCalled();
    await userEvent.click(screen.getByRole("button", { name: t.confirm.confirm }));
    expect(onsave).toHaveBeenCalledWith([
      { kind: "customer", plan: null, field: "first_name", ask: "not_asked" },
      { kind: "customer", plan: "pro", field: "age", ask: "not_asked" },
    ]);
  });

  it("puts a plan's cell back to every customer's, and discards edits", async () => {
    const onsave = vi.fn();
    render(FieldsView, { view: { kind: "shown", answer: fixtures.changed }, onsave });
    expect(select("Age", "Customers on Pro").value).toBe("not_asked");
    await userEvent.selectOptions(select("Age", "Customers on Pro"), "");
    expect(screen.getByText(t.actions.count(1))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t.actions.discard }));
    expect(screen.getByText(t.actions.none)).toBeTruthy();
    expect(select("Age", "Customers on Pro").value).toBe("not_asked");
  });

  it("previews the sign-up form for the kind chosen, with what is optional and what is not asked", async () => {
    render(FieldsView, { view: { kind: "shown", answer: fixtures.changed } });
    await userEvent.selectOptions(screen.getByRole("combobox", { name: t.preview.choose }), "customer:pro");
    const form = screen.getByRole("list", { name: t.rows.plan("Pro") });
    expect(within(form).queryByText("First name")).toBeNull();
    expect(within(form).getByText("Last name").parentElement?.textContent).toContain(t.preview.optional);
    expect(within(form).getByText(t.preview.password)).toBeTruthy();
    expect(screen.getByText(t.preview.notAsked("First name, Age"))).toBeTruthy();
    await userEvent.selectOptions(screen.getByRole("combobox", { name: t.preview.choose }), "customer:free");
    expect(within(screen.getByRole("list", { name: t.rows.plan("Free") })).getByText(t.preview.age(16))).toBeTruthy();
  });

  it("lets someone without settings:manage read and not change", () => {
    render(FieldsView, { view: { kind: "shown", answer: fixtures.readOnly } });
    expect(screen.getByText(t.viewOnly.title)).toBeTruthy();
    expect(select("Last name", "Customers").disabled).toBe(true);
    expect(screen.queryByRole("button", { name: t.actions.review })).toBeNull();
  });

  it("lists the latest changes with who made them and when", () => {
    render(FieldsView, { view: { kind: "shown", answer: fixtures.changed } });
    expect(screen.getAllByText(`${t.history.by("Jesse", true)} · ${t.time("2026-12-25T15:20:00Z")}`).length).toBe(2);
    expect(screen.getByText(t.history.line("Customers on Pro", "Age", "Not asked"))).toBeTruthy();
    expect(screen.getByText(t.history.line("Staff", "Last name", "Not asked"))).toBeTruthy();
  });

  it("says a save done, a save refused and a page refused in plain words", () => {
    const { unmount } = render(FieldsView, { view: { kind: "shown", answer: fixtures.changed, saved: 2 } });
    expect(screen.getByText(t.saved(2))).toBeTruthy();
    unmount();
    const refused = render(FieldsView, { view: { kind: "shown", answer: fixtures.defaults, error: fixtures.locked } });
    expect(screen.getByText(t.refusals.field_locked!.title)).toBeTruthy();
    expect(screen.getByText(fixtures.locked.message)).toBeTruthy();
    refused.unmount();
    render(FieldsView, { view: { kind: "refused", error: fixtures.notFound } });
    expect(screen.getByText(t.refusals.not_found!.title)).toBeTruthy();
  });

  it("works out each cell and the changes from the edits", () => {
    const answer = fixtures.changed;
    const [customers, , pro, staff] = answer.rows;
    expect(asksWith(answer, pro!, "last_name", {})).toBe("asked");
    expect(asksWith(answer, pro!, "last_name", { "customer/last_name": "not_asked" })).toBe("not_asked");
    expect(asksWith(answer, staff!, "age", { "staff/age": "required" })).toBe("not_asked");
    expect(changesOf(answer, { "customer/last_name": "asked", "staff/email": "not_asked" })).toEqual([]);
    expect(formOf(answer, customers!, {}).hidden).toEqual([]);
  });

  it("has words for every refusal its endpoints declare", () => {
    for (const endpoint of [identityFieldsGet, identityFieldsSet]) {
      for (const code of endpoint.refusals) expect(t.refusals[code], code).toBeTruthy();
    }
  });
});
