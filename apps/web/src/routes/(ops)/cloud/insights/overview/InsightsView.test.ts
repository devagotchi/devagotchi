import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { opsInsightsGet } from "../../../../../api/generated/ops.ts";
import type { Permission } from "../../../../../api/generated/identity.ts";
import { opens, sectionsFor } from "../../../section.ts";
import { sections } from "../../../sections.ts";
import InsightsView from "./InsightsView.svelte";
import { content } from "./content.ts";
import { noCustomers, off, quiet, suppressed, week } from "./fixtures.ts";
import { duration, text, withheldIn } from "./state.ts";

describe("InsightsView", () => {
  it("draws visits, sign-ups and what the spaces used, every figure the engine's", () => {
    render(InsightsView, { view: { kind: "shown", answer: week }, days: 7 });
    for (const title of Object.values(content.sections)) expect(screen.getByRole("heading", { name: title, level: 2 })).toBeTruthy();
    for (const label of [content.figures.visitors, content.figures.made, content.figures.calls, content.figures.failures]) {
      expect(screen.getByRole("group", { name: label })).toBeTruthy();
    }
    for (const title of [content.daily.title, content.funnel.title, content.madeDaily.title, content.callsDaily.title, content.tools.title, content.plans.title]) {
      expect(screen.getAllByText(title).length).toBeGreaterThan(0);
    }
    expect(screen.getByText(content.funnel.steps.board!)).toBeTruthy();
    expect(screen.getByText("newsletter|email|launch")).toBeTruthy();
    // Each space's own, as a table, for a role that may read customers.
    expect(screen.getByRole("table", { name: content.tenants.caption })).toBeTruthy();
    expect(screen.getByText(content.space("t-amber-otter"))).toBeTruthy();
    expect(screen.queryByText(content.suppressed.title(1))).toBeNull();
  });

  it("says a count the engine withheld in words, never as a number, and how many are not shown", () => {
    render(InsightsView, { view: { kind: "shown", answer: suppressed }, days: 7 });
    const held = withheldIn(suppressed);
    expect(held).toBeGreaterThan(10);
    expect(screen.getByText(content.suppressed.title(held))).toBeTruthy();
    const waiting = screen.getByRole("group", { name: content.figures.waiting });
    expect(within(waiting).getByText(content.withheld.fewer(5))).toBeTruthy();
    expect(screen.getAllByText(content.withheld.inferable).length).toBeGreaterThan(0);
    expect(text("fewer", 5)).toBe("Fewer than 5");
    expect(text(1234, 5)).toBe((1234).toLocaleString());
  });

  it("leaves each space's own figures out for a role that may not read customers, and says why", () => {
    render(InsightsView, { view: { kind: "shown", answer: noCustomers }, days: 7 });
    expect(screen.queryByRole("table", { name: content.tenants.caption })).toBeNull();
    expect(screen.getByText(content.tenants.hidden.title)).toBeTruthy();
  });

  it("changes the range on a press, the chosen one marked", async () => {
    const onrange = vi.fn();
    render(InsightsView, { view: { kind: "shown", answer: week }, days: 7, onrange });
    const range = screen.getByRole("group", { name: content.range.label });
    expect(within(range).getByRole("button", { name: content.range.days(7) }).getAttribute("aria-pressed")).toBe("true");
    await userEvent.click(within(range).getByRole("button", { name: content.range.days(90) }));
    expect(onrange).toHaveBeenCalledWith(90);
  });

  it("says when the hub keeps no measurements, and where they are set; and when nothing is counted yet", () => {
    const { unmount } = render(InsightsView, { view: { kind: "shown", answer: off }, days: 30 });
    expect(screen.getByText(content.off.title)).toBeTruthy();
    expect(screen.getByRole("link", { name: content.settings.label }).getAttribute("href")).toBe("/admin#visits");
    unmount();
    render(InsightsView, { view: { kind: "shown", answer: quiet }, days: 7 });
    expect(screen.getByText(content.tenants.empty)).toBeTruthy();
  });

  it("writes a time in calls in words", () => {
    expect(duration(420)).toBe("420 ms");
    expect(duration(12_300)).toBe("12.3 s");
    expect(duration(749_700)).toBe("12 min");
    expect(duration(7_380_000)).toBe("2 h 3 min");
  });

  it("is Cloud Admin's Activity section, behind no flag now it is finished, with words for every refusal its endpoint declares", () => {
    const section = sections.find((each) => each.folder === "insights");
    expect(section?.label).toBe("Activity");
    expect(section?.pages[0]?.requires).toEqual({ access: "insights:read" });
    expect(opsInsightsGet.flag).toBeUndefined();
    for (const code of opsInsightsGet.refusals) expect(content.refusals[code], code).toBeTruthy();
  });
});

describe("who opens Activity and Settings › Flags, by the one answer", () => {
  // Each built-in role's permissions, as docs/roles-and-permissions.md publishes them from the matrix.
  const roles: Record<string, Permission[]> = {
    support: ["service:read", "customers:read", "staff:read", "audit:read", "support:access"],
    readOnly: ["service:read", "customers:read", "billing:read", "providers:read", "staff:read", "insights:read", "audit:read", "content:read"],
    operations: ["service:read", "service:manage", "settings:manage", "customers:read", "providers:read", "providers:manage", "insights:read", "audit:read"],
    admin: ["service:read", "service:manage", "settings:manage", "customers:read", "customers:manage", "invites:manage", "plans:manage", "billing:read", "billing:manage", "providers:read", "providers:manage", "staff:read", "staff:manage", "roles:manage", "insights:read", "audit:read", "support:access", "content:read", "content:manage"],
  };
  const session = (permissions: Permission[], staff = true) => ({ staff, permissions, flags: {} });
  const activity = "/cloud/insights/overview";
  const flags = "/cloud/settings/flags";

  it("shows a customer neither, whatever they hold", () => {
    expect(sectionsFor(sections, session(roles.admin!, false))).toEqual([]);
  });

  it("opens Flags to Support and not Activity, which needs insights:read", () => {
    expect(opens(sections, flags, session(roles.support!))).toBe(true);
    expect(opens(sections, activity, session(roles.support!))).toBe(false);
    expect(sectionsFor(sections, session(roles.support!)).map((section) => section.folder)).not.toContain("insights");
  });

  it("opens both to Read-only, Operations and Admin", () => {
    for (const role of ["readOnly", "operations", "admin"]) {
      expect(opens(sections, flags, session(roles[role]!)), role).toBe(true);
      expect(opens(sections, activity, session(roles[role]!)), role).toBe(true);
    }
  });
});
