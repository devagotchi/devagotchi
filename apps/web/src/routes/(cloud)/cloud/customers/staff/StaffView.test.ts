import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { authzGrant, authzRevoke, authzStaffGet } from "../../../../../api/generated/authz.ts";
import { tenancyRoleLinkMake } from "../../../../../api/generated/tenancy.ts";
import { content as t } from "./content.ts";
import { asStaff, beyond, empty, lead, staff, staffLink } from "./fixtures.ts";
import { untilOf } from "./state.ts";
import StaffView from "./StaffView.svelte";

const now = 1797000000;

describe("StaffView", () => {
  it("lists each role each person holds, who gave it, since and until when", () => {
    render(StaffView, { view: { kind: "shown", staff }, now });
    const table = screen.getByRole("table", { name: t.caption });
    const rows = within(table)
      .getAllByRole("row")
      .slice(1)
      .map((row) => row.textContent ?? "");
    expect(rows).toHaveLength(4);
    expect(rows[0]).toContain("Jesse");
    expect(rows[0]).toContain(t.you);
    expect(rows[0]).toContain("Admin");
    expect(rows[0]).toContain(t.server);
    expect(rows[0]).toContain(t.forGood);
    expect(rows[2]).toContain("Support");
    expect(rows[2]).toContain(t.until(t.time(1801353600)));
    expect(rows[1]).toContain(t.given("Jesse", t.time(1796950000)));
    expect(rows[3]).toContain("Robin");
    expect(rows[3]).toContain(t.ranOut(t.time(1796500000)));
  });

  it("gives a role to someone on the staff, for good or until the end of a day", async () => {
    const ongrant = vi.fn();
    render(StaffView, { view: { kind: "shown", staff }, ongrant, now });
    await userEvent.selectOptions(screen.getByLabelText(t.give.person), "acct_avery");
    await userEvent.selectOptions(screen.getByLabelText(t.give.role), "billing");
    await userEvent.click(screen.getByRole("button", { name: t.give.button }));
    expect(ongrant).toHaveBeenLastCalledWith("acct_avery", "billing", undefined);
    await userEvent.type(screen.getByLabelText(t.give.ends), "2027-01-31");
    await userEvent.click(screen.getByRole("button", { name: t.give.button }));
    expect(ongrant).toHaveBeenLastCalledWith("acct_avery", "billing", Date.UTC(2027, 1, 1) / 1000);
  });

  it("refuses an end that is not a day still to come, and gives nothing", async () => {
    const ongrant = vi.fn();
    render(StaffView, { view: { kind: "shown", staff }, ongrant, now });
    await userEvent.selectOptions(screen.getByLabelText(t.give.person), "acct_avery");
    await userEvent.selectOptions(screen.getByLabelText(t.give.role), "billing");
    await userEvent.type(screen.getByLabelText(t.give.ends), "2020-01-01");
    await userEvent.click(screen.getByRole("button", { name: t.give.button }));
    expect(ongrant).not.toHaveBeenCalled();
    expect(screen.getByText(t.give.endsInvalid)).toBeTruthy();
    expect(untilOf("31/01/2027", now)).toBeNull();
    expect(untilOf("2027-02-30", now)).toBeNull();
    expect(untilOf("", now)).toBeUndefined();
  });

  it("offers only the roles the person's own permissions cover", () => {
    render(StaffView, { view: { kind: "shown", staff: lead }, now });
    const offered = within(screen.getByLabelText(t.give.role))
      .getAllByRole("option")
      .map((option) => option.textContent);
    expect(offered).not.toContain("Admin");
    expect(offered).toContain("Support");
    expect(screen.queryByRole("button", { name: t.removeLabel("Jesse", "Admin") })).toBeNull();
    expect(screen.getByRole("button", { name: t.removeLabel("Avery", "Support") })).toBeTruthy();
  });

  it("takes a role away", async () => {
    const onremove = vi.fn();
    render(StaffView, { view: { kind: "shown", staff }, onremove, now });
    await userEvent.click(screen.getByRole("button", { name: t.removeLabel("Avery", "Support") }));
    expect(onremove).toHaveBeenCalledWith("acct_avery", "support");
  });

  it("makes a Read-only or an Admin link and shows it once, to copy", async () => {
    const oninvite = vi.fn();
    const { rerender } = render(StaffView, { view: { kind: "shown", staff }, oninvite, now });
    await userEvent.click(screen.getByRole("button", { name: t.invite.staff }));
    expect(oninvite).toHaveBeenCalledWith("staff");
    await userEvent.click(screen.getByRole("button", { name: t.invite.operator }));
    expect(oninvite).toHaveBeenCalledWith("operator");
    await rerender({ view: { kind: "shown", staff, made: staffLink }, oninvite, now });
    expect(screen.getByText(t.invite.made("Read-only", 15))).toBeTruthy();
    expect(screen.getByText(staffLink.link)).toBeTruthy();
  });

  it("offers a staff member without staff:manage nothing to change", () => {
    render(StaffView, { view: { kind: "shown", staff: asStaff }, now });
    expect(screen.getByText(t.viewOnly.title)).toBeTruthy();
    expect(screen.queryByRole("button", { name: t.invite.staff })).toBeNull();
    expect(screen.queryByRole("heading", { name: t.give.title })).toBeNull();
    expect(screen.queryByRole("button", { name: t.remove })).toBeNull();
  });

  it("says why a change was refused", () => {
    render(StaffView, { view: { kind: "shown", staff: lead, error: beyond }, now });
    expect(screen.getByText(t.refusals.beyond_your_permissions!.title)).toBeTruthy();
    expect(screen.getByText(beyond.message)).toBeTruthy();
  });

  it("says nobody holds a role yet and how to add someone", () => {
    render(StaffView, { view: { kind: "shown", staff: empty }, now });
    expect(screen.getByText(t.empty.title)).toBeTruthy();
    expect(screen.getByRole("heading", { name: t.invite.title })).toBeTruthy();
  });

  it("has words for every refusal its endpoints declare", () => {
    for (const endpoint of [authzStaffGet, authzGrant, authzRevoke, tenancyRoleLinkMake]) {
      for (const code of endpoint.refusals) expect(t.refusals[code], `${endpoint.name} ${code}`).toBeTruthy();
    }
  });
});
