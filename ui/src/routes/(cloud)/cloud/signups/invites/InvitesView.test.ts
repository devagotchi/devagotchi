import { render, screen } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { tenancyInviteMake, tenancyInviteRevoke, tenancyInvitesList } from "../../../../../api/generated/tenancy.ts";
import InvitesView from "./InvitesView.svelte";
import { content } from "./content.ts";
import { fixtures, readOnly } from "./fixtures.ts";
import { blankInvite, makeOf } from "./state.ts";

describe("InvitesView", () => {
  it("makes an invite from the form, as the engine takes it", async () => {
    const onmake = vi.fn();
    render(InvitesView, { view: { kind: "shown", invites: fixtures.empty }, onmake });
    await userEvent.type(screen.getByLabelText(content.form.label), "For Grace");
    await userEvent.selectOptions(screen.getByLabelText(content.form.plan), "pro");
    await userEvent.click(screen.getByRole("button", { name: content.form.submit }));
    const choice = onmake.mock.calls[0]?.[0];
    expect(makeOf(choice)).toEqual({ label: "For Grace", uses: 1, days: 7, plan: "pro", grant: null });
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
    });
  });

  it("lists each invite with its state, its uses and who used it, and revokes a live one", async () => {
    const onrevoke = vi.fn();
    render(InvitesView, { view: { kind: "shown", invites: fixtures.some }, onrevoke });
    expect(screen.getByText("grace, alan, katherine")).toBeTruthy();
    expect(screen.getByText(content.list.uses(3, null))).toBeTruthy();
    expect(screen.getAllByText(content.list.states.revoked as string).length).toBeGreaterThan(0);
    const revoke = screen.getAllByRole("button", { name: /^Revoke the invite/ });
    expect(revoke).toHaveLength(2);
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

  it("has words for every refusal the invites' endpoints declare", () => {
    for (const endpoint of [tenancyInvitesList, tenancyInviteMake, tenancyInviteRevoke]) {
      for (const code of endpoint.refusals) expect(content.refusals[code], code).toBeTruthy();
    }
  });
});
