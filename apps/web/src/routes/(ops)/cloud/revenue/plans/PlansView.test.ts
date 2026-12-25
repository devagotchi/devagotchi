import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { content } from "../../content.ts";
import { notFound, plansAsStaff, plansFromSite, plansSaved } from "../../fixtures.ts";
import PlansView from "./PlansView.svelte";

const t = content.plans;

describe("PlansView", () => {
  it("names the page, with how many plans and its one main action, saving", async () => {
    const onsave = vi.fn();
    render(PlansView, { view: { kind: "shown", plans: plansSaved }, onsave });
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(t.title);
    const header = screen.getByRole("banner");
    expect(within(header).getByText(t.count(2))).toBeTruthy();
    expect(within(header).queryByText(t.fromSite)).toBeNull();
    await userEvent.click(within(header).getByRole("button", { name: t.save }));
    expect(onsave).toHaveBeenCalledTimes(1);
    const [plans] = onsave.mock.calls[0] as [Array<{ id: string; default: boolean; limits: Record<string, number | null> }>];
    expect(plans.map((plan) => plan.id)).toEqual(["free", "pro"]);
    expect(plans[1]?.limits.machines).toBeNull();
  });

  it("says when the plans are still the site file's", () => {
    render(PlansView, { view: { kind: "shown", plans: plansFromSite } });
    expect(within(screen.getByRole("banner")).getByText(t.fromSite)).toBeTruthy();
  });

  it("shows staff the plans without the ways to change them", () => {
    render(PlansView, { view: { kind: "shown", plans: plansAsStaff } });
    expect(screen.getByText(content.staffOnly.title)).toBeTruthy();
    expect(screen.queryByRole("button", { name: t.save })).toBeNull();
    expect(screen.queryByRole("button", { name: t.add })).toBeNull();
  });

  it("keeps how plans work one step away", () => {
    render(PlansView, { view: { kind: "shown", plans: plansSaved } });
    const details = screen.getByText(content.how).closest("details");
    expect(details?.open).toBe(false);
    expect(details?.textContent).toContain(t.help[1]);
  });

  it("says why it could not be read", () => {
    render(PlansView, { view: { kind: "refused", error: notFound } });
    expect(screen.getByText(notFound.message)).toBeTruthy();
  });
});
