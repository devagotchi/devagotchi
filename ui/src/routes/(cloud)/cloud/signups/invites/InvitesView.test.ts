import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import {
  tenancyInviteAddress,
  tenancyInviteMake,
  tenancyInvitePreview,
  tenancyInviteRevoke,
  tenancyInvitesList,
} from "../../../../../api/generated/tenancy.ts";
import InvitesView from "./InvitesView.svelte";
import { content } from "./content.ts";
import { fixtures, readOnly } from "./fixtures.ts";
import { addressOffer, askOf, blankInvite, makeOf } from "./state.ts";

describe("InvitesView", () => {
  it("makes an invite from the form, as the engine takes it", async () => {
    const onmake = vi.fn();
    render(InvitesView, { view: { kind: "shown", invites: fixtures.empty }, onmake });
    await userEvent.type(screen.getByLabelText(content.form.label), "For Grace");
    await userEvent.selectOptions(screen.getByLabelText(content.form.plan), "pro");
    await userEvent.click(screen.getByRole("button", { name: content.form.submit }));
    const choice = onmake.mock.calls[0]?.[0];
    expect(makeOf(choice)).toEqual({
      label: "For Grace",
      uses: 1,
      days: 7,
      plan: "pro",
      grant: null,
      email: null,
      note: fixtures.note,
      offers: [],
      address: null,
    });
  });

  it("sends an invite to a person with the team's note, the site's to start with, and its offers", async () => {
    const onmake = vi.fn();
    const onpreview = vi.fn();
    render(InvitesView, { view: { kind: "shown", invites: fixtures.empty }, onmake, onpreview });
    const note = screen.getByLabelText(content.form.note) as HTMLTextAreaElement;
    expect(note.value).toBe(fixtures.note);
    await userEvent.type(screen.getByLabelText(content.form.email), "grace@example.com");
    expect(screen.getByText(content.form.emailed)).toBeTruthy();
    expect(screen.queryByLabelText(content.form.uses)).toBeNull();
    await userEvent.type(note, " Welcome, Grace.");
    await userEvent.click(screen.getByRole("button", { name: content.form.addOffer }));
    await userEvent.type(screen.getByLabelText(content.form.offerPercent(1)), "50");
    await userEvent.type(screen.getByLabelText(content.form.offerMonths(1)), "3");
    await userEvent.click(screen.getByRole("button", { name: content.form.addOffer }));
    await userEvent.type(screen.getByLabelText(content.form.offerPercent(2)), "20");
    await userEvent.selectOptions(screen.getByLabelText(content.form.offerDuration(2)), "forever");
    expect(screen.queryByLabelText(content.form.offerMonths(2))).toBeNull();
    await userEvent.click(screen.getByRole("button", { name: content.form.preview }));
    expect(makeOf(onpreview.mock.calls[0]?.[0])).toMatchObject({
      uses: 1,
      email: "grace@example.com",
      note: `${fixtures.note} Welcome, Grace.`,
      offers: [
        { percent_off: 50, duration: "repeating", months: 3 },
        { percent_off: 20, duration: "forever", months: null },
      ],
    });
    await userEvent.click(screen.getByRole("button", { name: content.form.send }));
    expect(onmake).toHaveBeenCalled();
  });

  it("says a person's invite is handed over where the hub sends no mail", async () => {
    render(InvitesView, { view: { kind: "shown", invites: fixtures.noMail } });
    await userEvent.type(screen.getByLabelText(content.form.email), "grace@example.com");
    expect(screen.getByText(content.form.handOver)).toBeTruthy();
  });

  it("previews what an invite says: what they receive, the note and the offers", () => {
    render(InvitesView, { view: { kind: "shown", invites: fixtures.empty, preview: fixtures.message } });
    expect(screen.getByText(content.message.preview)).toBeTruthy();
    expect(screen.getByRole("list", { name: content.message.receives }).textContent).toContain("The Pro plan ($12 a month)");
    expect(screen.getByRole("list", { name: content.message.offers }).textContent).toContain("20% off for life");
    expect(screen.getByText(fixtures.message.subject)).toBeTruthy();
  });

  it("says a made invite was emailed, or gives its message to hand over", () => {
    const { unmount } = render(InvitesView, { view: { kind: "shown", invites: fixtures.some, made: fixtures.emailed } });
    expect(screen.getByText(content.message.emailed("grace@example.com"))).toBeTruthy();
    unmount();
    const again = render(InvitesView, { view: { kind: "shown", invites: fixtures.some, made: fixtures.handOver } });
    expect(screen.getByText(content.message.handOver)).toBeTruthy();
    expect(screen.getByText(content.message.whole)).toBeTruthy();
    again.unmount();
    render(InvitesView, { view: { kind: "shown", invites: fixtures.some, made: fixtures.emailFailed } });
    expect(screen.getByText(content.message.emailFailed)).toBeTruthy();
    expect(screen.getByText("mailbox_refused: 550 no such user")).toBeTruthy();
  });

  it("lists how each went out, whether it was opened, and what taking it made", () => {
    render(InvitesView, { view: { kind: "shown", invites: fixtures.some } });
    expect(screen.getAllByText(content.list.sent.email as string).length).toBeGreaterThan(0);
    expect(screen.getAllByText(content.list.opened(content.time(1_800_000_300))).length).toBeGreaterThan(0);
    const made = screen.getByText(/their own space, the hub's/);
    expect(made.textContent).toContain(content.list.took("Pro"));
    expect(made.textContent).toContain("50% off for your first 3 months");
    expect(made.textContent).toContain("20% off for life");
  });

  it("asks the early-adopter offer only when it is ticked", async () => {
    render(InvitesView, { view: { kind: "shown", invites: fixtures.empty } });
    expect(screen.queryByLabelText(content.form.cohort)).toBeNull();
    await userEvent.click(screen.getByLabelText(content.form.early));
    expect(screen.getByLabelText(content.form.cohort)).toBeTruthy();
    expect(makeOf({ ...blankInvite(), early: true, uses: "many" })).toEqual({
      label: "",
      uses: null,
      days: 7,
      plan: null,
      grant: { cohort: "early-adopters", ends: "" },
      email: null,
      note: "",
      offers: [],
      address: null,
    });
  });

  it("lists each invite with its state, its uses and who used it, and revokes a live one", async () => {
    const onrevoke = vi.fn();
    render(InvitesView, { view: { kind: "shown", invites: fixtures.some }, onrevoke });
    for (const who of ["grace", "alan", "katherine"]) expect(screen.getAllByText(who).length).toBeGreaterThan(0);
    expect(screen.getByText(content.list.uses(3, null))).toBeTruthy();
    expect(screen.getAllByText(content.list.states.revoked as string).length).toBeGreaterThan(0);
    const revoke = screen.getAllByRole("button", { name: /^Revoke the invite/ });
    expect(revoke).toHaveLength(3);
    await userEvent.click(revoke[0]!);
    expect(onrevoke).toHaveBeenCalledWith("inv_abcdefghijklmnop");
  });

  it("shows a new invite's link and code this once", () => {
    const made = { invite: fixtures.some.invites[0]!, code: fixtures.madeCode, link: `https://x.test/signup#invite=${fixtures.madeCode}` };
    render(InvitesView, { view: { kind: "shown", invites: fixtures.some, made } });
    expect(screen.getByText(content.made.title)).toBeTruthy();
    expect(screen.getByText(made.link)).toBeTruthy();
  });

  it("lets staff without invites:manage only see", () => {
    render(InvitesView, { view: { kind: "shown", invites: readOnly } });
    expect(screen.queryByRole("button", { name: content.form.submit })).toBeNull();
    expect(screen.queryAllByRole("button", { name: /^Revoke the invite/ })).toHaveLength(0);
  });

  it("asks the engine for a friendly address from who it is for, fills its proposal and sends it", async () => {
    const onaddress = vi.fn();
    const onmake = vi.fn();
    const view = { kind: "shown" as const, invites: fixtures.empty };
    const { rerender } = render(InvitesView, { view, start: { plan: "pro" }, onaddress, onmake });
    expect(screen.getByText(content.form.addressLegend)).toBeTruthy();
    await userEvent.type(screen.getByLabelText(content.form.label), "Grace Hopper");
    await userEvent.type(screen.getByLabelText(content.form.email), "grace@example.com");
    expect(onaddress).toHaveBeenLastCalledWith({ label: "", name: "Grace Hopper", email: "grace@example.com", plan: "pro" });
    await rerender({ view, start: { plan: "pro" }, onaddress, onmake, address: fixtures.address.proposed });
    const field = screen.getByLabelText(content.form.address) as HTMLInputElement;
    expect(field.value).toBe("grace-hopper");
    expect(screen.getByText(fixtures.address.proposed.message)).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.form.send }));
    expect(makeOf(onmake.mock.calls[0]?.[0]).address).toBe("grace-hopper");
  });

  it("lets staff change the address and says at the field when it is taken, kept or not one", async () => {
    const onaddress = vi.fn();
    const view = { kind: "shown" as const, invites: fixtures.empty };
    const start = { label: "Grace Hopper", email: "grace@example.com", plan: "pro" };
    const { rerender } = render(InvitesView, { view, start, onaddress, address: fixtures.address.proposed });
    const field = screen.getByLabelText(content.form.address) as HTMLInputElement;
    await userEvent.clear(field);
    await userEvent.type(field, "Hopper-Labs");
    expect(onaddress).toHaveBeenLastCalledWith({ label: "Hopper-Labs", name: "Grace Hopper", email: "grace@example.com", plan: "pro" });
    expect(screen.getByText(content.form.addressChecking)).toBeTruthy();
    for (const said of [fixtures.address.taken, fixtures.address.reserved, fixtures.address.invalid]) {
      await userEvent.clear(field);
      await userEvent.type(field, said.label);
      await rerender({ view, start, onaddress, address: said });
      expect(field.getAttribute("aria-invalid")).toBe("true");
      expect(screen.getByText(said.message)).toBeTruthy();
    }
    await userEvent.clear(field);
    expect(screen.getByText(content.form.addressEmpty)).toBeTruthy();
  });

  it("offers no friendly address on a plan with a random address only, for many, or on a hub with none", async () => {
    const onmake = vi.fn();
    const onaddress = vi.fn();
    const start = { label: "Grace Hopper", email: "grace@example.com", plan: "free", address: "grace-hopper" };
    const { unmount } = render(InvitesView, { view: { kind: "shown", invites: fixtures.empty }, start, onmake, onaddress });
    expect(screen.getByText(content.form.addressNotInPlan("Free"))).toBeTruthy();
    expect(screen.queryByLabelText(content.form.address)).toBeNull();
    expect(onaddress).not.toHaveBeenCalled();
    await userEvent.click(screen.getByRole("button", { name: content.form.send }));
    expect(makeOf(onmake.mock.calls[0]?.[0]).address).toBeNull();
    unmount();
    expect(addressOffer(fixtures.empty, { ...blankInvite(), plan: "pro", uses: "many" })).toBe("many");
    expect(addressOffer(fixtures.empty, { ...blankInvite(), plan: "pro" })).toBe("offered");
    expect(addressOffer(fixtures.empty, blankInvite())).toBe("not_in_plan");
    expect(addressOffer(fixtures.noAddresses, { ...blankInvite(), plan: "pro" })).toBe("none");
    expect(askOf({ ...blankInvite(), label: " Grace ", address: "kept", addressTyped: false }).label).toBe("");
    render(InvitesView, { view: { kind: "shown", invites: fixtures.noAddresses }, start: { plan: "pro" } });
    expect(screen.queryByText(content.form.addressLegend)).toBeNull();
  });

  it("lists the address an invite gives, and where the space it made answers", () => {
    render(InvitesView, { view: { kind: "shown", invites: fixtures.some } });
    expect(screen.getAllByText(/at https:\/\/grace-hopper\.hub\.example\.test/).length).toBeGreaterThan(0);
    expect(screen.getByText(/answers at brave-heron-42\.hub\.example\.test, katherine-johnson\.hub\.example\.test/)).toBeTruthy();
  });

  it("has words for every refusal the invites' endpoints declare", () => {
    for (const endpoint of [tenancyInvitesList, tenancyInviteMake, tenancyInvitePreview, tenancyInviteRevoke, tenancyInviteAddress]) {
      for (const code of endpoint.refusals) expect(content.refusals[code], code).toBeTruthy();
    }
  });
});
