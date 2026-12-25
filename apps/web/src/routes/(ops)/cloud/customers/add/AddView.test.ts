import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { tenancyCustomerForm, tenancyCustomerMake } from "../../../../../api/generated/tenancy.ts";
import AddView from "./AddView.svelte";
import { content } from "./content.ts";
import { fixtures } from "./fixtures.ts";
import { addressOffer, blankCustomer, makeOf } from "./state.ts";

const t = content.form;

describe("AddView", () => {
  it("asks who they are, and adds them with what the form chose", async () => {
    const onadd = vi.fn();
    render(AddView, { view: { kind: "shown", form: fixtures.form }, onadd });
    const submit = screen.getByRole("button", { name: t.submit });
    expect(submit.hasAttribute("disabled")).toBe(true);
    expect(screen.getByText(t.needed)).toBeTruthy();
    await userEvent.type(screen.getByLabelText(t.first), "Grace");
    await userEvent.type(screen.getByLabelText(t.last), "Hopper");
    await userEvent.type(screen.getByLabelText(t.email), "grace@example.com");
    await userEvent.selectOptions(screen.getByLabelText(t.plan), "pro");
    await userEvent.click(screen.getByRole("button", { name: t.addOffer }));
    await userEvent.type(screen.getByLabelText(t.offerPercent(1)), "50");
    await userEvent.type(screen.getByLabelText(t.offerMonths(1)), "3");
    await userEvent.selectOptions(screen.getByLabelText(t.days), "30");
    await userEvent.click(screen.getByRole("button", { name: t.submit }));
    expect(onadd).toHaveBeenCalledOnce();
    const [choice, offered] = onadd.mock.calls[0] as [Parameters<typeof makeOf>[0], Parameters<typeof makeOf>[1]];
    expect(makeOf(choice, offered)).toMatchObject({
      email: "grace@example.com",
      first_name: "Grace",
      last_name: "Hopper",
      plan: "pro",
      note: fixtures.form.note,
      offers: [{ percent_off: 50, duration: "repeating", months: 3 }],
      days: 30,
    });
  });

  it("starts with the site's note and the engine's days, and says how the welcome goes out", () => {
    const { unmount } = render(AddView, { view: { kind: "shown", form: fixtures.form } });
    expect((screen.getByLabelText(t.note) as HTMLTextAreaElement).value).toBe(fixtures.form.note);
    expect((screen.getByLabelText(t.days) as HTMLSelectElement).value).toBe("7");
    expect(screen.getByText(t.emailed)).toBeTruthy();
    unmount();
    render(AddView, { view: { kind: "shown", form: fixtures.plain } });
    expect(screen.getByText(t.handOver)).toBeTruthy();
    expect(screen.queryByLabelText(t.address)).toBeNull();
  });

  it("offers a friendly address only where the hub gives one and the plan includes one", () => {
    const choice = blankCustomer(fixtures.form);
    expect(addressOffer(fixtures.form, choice)).toBe("not_in_plan");
    expect(addressOffer(fixtures.form, { ...choice, plan: "pro" })).toBe("offered");
    expect(addressOffer(fixtures.plain, { ...choice, plan: "pro" })).toBe("none");
    expect(makeOf({ ...choice, address: "Grace-Hopper " }, "not_in_plan").address).toBeNull();
    expect(makeOf({ ...choice, address: "Grace-Hopper " }, "offered").address).toBe("grace-hopper");
  });

  it("shows the welcome link once with a copy button, whether it was emailed, and their account", () => {
    render(AddView, { view: { kind: "shown", form: fixtures.form, made: fixtures.made } });
    expect(screen.getByText(content.made.title("Grace Hopper"))).toBeTruthy();
    expect(screen.getByText(content.made.emailed("grace@example.com"))).toBeTruthy();
    expect(screen.getByText(fixtures.made.link)).toBeTruthy();
    expect(screen.getByRole("link", { name: "Grace Hopper" }).getAttribute("href")).toBe(content.paths.accounts);
    expect(screen.queryByText(content.made.message)).toBeNull();
    expect(screen.queryByRole("button", { name: t.submit })).toBeNull();
  });

  it("gives the whole message to hand over when the welcome was not emailed", () => {
    render(AddView, { view: { kind: "shown", form: fixtures.plain, made: fixtures.handedOver } });
    expect(screen.getByText(content.made.handOver)).toBeTruthy();
    expect(screen.getByText(content.made.message)).toBeTruthy();
  });

  it("says why when the customer was not added, and keeps the form", () => {
    render(AddView, { view: { kind: "shown", form: fixtures.form, error: fixtures.emailTaken } });
    expect(screen.getByText(content.refusals.email_taken ?? "")).toBeTruthy();
    expect(screen.getByRole("button", { name: t.submit })).toBeTruthy();
  });

  it("asks their names as the plan chosen asks them of its customers", async () => {
    const onadd = vi.fn();
    render(AddView, { view: { kind: "shown", form: fixtures.lean }, onadd });
    expect(screen.getByLabelText(t.last)).toBeTruthy();
    await userEvent.selectOptions(screen.getByLabelText(t.plan), "pro");
    expect(screen.queryByLabelText(t.last)).toBeNull();
    expect((screen.getByLabelText(t.optional(t.first)) as HTMLInputElement).required).toBe(false);
    expect(screen.getByText(t.neededEmail)).toBeTruthy();
    await userEvent.type(screen.getByLabelText(t.email), "grace@example.com");
    await userEvent.click(screen.getByRole("button", { name: t.submit }));
    const [choice, offered] = onadd.mock.calls[0] as [Parameters<typeof makeOf>[0], Parameters<typeof makeOf>[1]];
    expect(makeOf(choice, offered)).toMatchObject({ email: "grace@example.com", first_name: "", last_name: "", plan: "pro" });
  });

  it("has words for every refusal its endpoints declare", () => {
    for (const endpoint of [tenancyCustomerForm, tenancyCustomerMake]) {
      for (const code of endpoint.refusals) expect(content.refusals[code], code).toBeTruthy();
    }
  });
});
