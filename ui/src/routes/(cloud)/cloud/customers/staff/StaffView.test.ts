import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { content } from "../../content.ts";
import { asStaff, console, empty, staffLink } from "../../fixtures.ts";
import StaffView from "./StaffView.svelte";

const t = content.staff;

describe("StaffView", () => {
  it("lists everyone on the staff with their role, who gave it and since when", () => {
    render(StaffView, { view: { kind: "shown", console } });
    const table = screen.getByRole("table", { name: t.caption });
    const [, first, second] = within(table).getAllByRole("row").map((row) => row.textContent ?? "");
    expect(first).toContain("Jesse");
    expect(first).toContain(t.you);
    expect(first).toContain(t.roles.operator);
    expect(first).toContain(t.server);
    expect(second).toContain("Avery");
    expect(second).toContain(t.roles.staff);
    expect(second).toContain("Jesse");
  });

  it("makes a staff or an operator link and shows it once, to copy", async () => {
    const oninvite = vi.fn();
    const { rerender } = render(StaffView, { view: { kind: "shown", console }, oninvite });
    await userEvent.click(screen.getByRole("button", { name: content.invite.staff }));
    expect(oninvite).toHaveBeenCalledWith("staff");
    await userEvent.click(screen.getByRole("button", { name: content.invite.operator }));
    expect(oninvite).toHaveBeenCalledWith("operator");
    await rerender({ view: { kind: "shown", console, made: staffLink }, oninvite });
    expect(screen.getByText(content.invite.made(t.roles.staff as string, 15))).toBeTruthy();
    expect(screen.getByText(staffLink.link)).toBeTruthy();
    expect(screen.getByRole("button", { name: content.invite.copy })).toBeTruthy();
  });

  it("takes a role away", async () => {
    const onremove = vi.fn();
    render(StaffView, { view: { kind: "shown", console }, onremove });
    await userEvent.click(screen.getByRole("button", { name: t.removeLabel("Avery", t.roles.staff as string) }));
    expect(onremove).toHaveBeenCalledWith("dg_avery", "staff");
  });

  it("offers staff no link and no removal", () => {
    render(StaffView, { view: { kind: "shown", console: asStaff } });
    expect(screen.getByText(content.staffOnly.title)).toBeTruthy();
    expect(screen.queryByRole("button", { name: content.invite.staff })).toBeNull();
    expect(screen.queryByRole("button", { name: t.removeLabel("Avery", t.roles.staff as string) })).toBeNull();
  });

  it("says nobody holds a role yet and how to add someone", () => {
    render(StaffView, { view: { kind: "shown", console: empty } });
    expect(screen.getByText(t.empty.title)).toBeTruthy();
    expect(screen.getByRole("heading", { name: content.invite.title })).toBeTruthy();
  });
});
