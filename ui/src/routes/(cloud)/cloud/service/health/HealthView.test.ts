import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { observeHealthGet } from "../../../../../api/generated/observe.ts";
import { sections } from "../../../sections.ts";
import HealthView from "./HealthView.svelte";
import { content } from "./content.ts";
import { busy, elsewhere, fresh, notYet } from "./fixtures.ts";

describe("HealthView", () => {
  it("draws the figures, the promises with their room left, the charts and each route, tool, table and host", () => {
    render(HealthView, { view: { kind: "shown", answer: busy }, hours: 24 });
    for (const label of [content.figures.requests, content.figures.errorRate, content.figures.p95, content.figures.toolCalls]) {
      expect(screen.getAllByText(label).length).toBeGreaterThan(0);
    }
    expect(screen.getAllByText("Pages and API reads").length).toBeGreaterThan(0);
    expect(screen.getAllByText(content.objectives.states.missed ?? "").length).toBeGreaterThan(0);
    expect(screen.getAllByText(content.objectives.states.not_measured ?? "").length).toBe(1);
    expect(screen.getAllByText(content.objectives.budgetText(-0.1564)).length).toBeGreaterThan(0);
    const routes = screen.getByRole("table", { name: content.routes.caption });
    expect(within(routes).getByText("GET /api/v1/machines")).toBeTruthy();
    const tools = screen.getByRole("table", { name: content.tools.caption });
    expect(within(tools).getAllByText(content.tools.via.machine ?? "").length).toBeGreaterThan(0);
    expect(screen.getByRole("table", { name: content.database.tables.caption })).toBeTruthy();
    expect(screen.getByRole("table", { name: content.outside.caption })).toBeTruthy();
    expect(screen.getAllByText(content.charts.traffic.title).length).toBeGreaterThan(0);
  });

  it("changes the range on a press, the one shown pressed", async () => {
    const onrange = vi.fn();
    render(HealthView, { view: { kind: "shown", answer: busy }, hours: 24, onrange });
    const range = screen.getByRole("group", { name: content.range.label });
    expect(within(range).getByRole("button", { name: content.range.hours[24] }).getAttribute("aria-pressed")).toBe("true");
    await userEvent.click(within(range).getByRole("button", { name: content.range.hours[1] }));
    expect(onrange).toHaveBeenCalledWith(1);
  });

  it("says when nothing is measured yet, still showing the promises", () => {
    render(HealthView, { view: { kind: "shown", answer: fresh }, hours: 1 });
    expect(screen.getByText(content.empty.title)).toBeTruthy();
    expect(screen.getByText(content.objectives.title)).toBeTruthy();
    expect(screen.queryByRole("table", { name: content.routes.caption })).toBeNull();
  });

  it("says where the processes are not read, and what was lost", () => {
    render(HealthView, { view: { kind: "shown", answer: elsewhere }, hours: 24 });
    expect(screen.getByText(content.process.notHere)).toBeTruthy();
    expect(screen.getByText(content.dropped(3, 0, 12))).toBeTruthy();
  });

  it("names a refusal in words, not available yet among them", () => {
    render(HealthView, { view: { kind: "refused", error: notYet }, hours: 24 });
    expect(screen.getByText(content.refusals.not_available ?? "")).toBeTruthy();
  });

  it("is Service's first page, for service:read behind the Service pages' flag, with words for every refusal its endpoint declares", () => {
    const service = sections.find((section) => section.folder === "service");
    expect(service?.pages.map((page) => page.href)).toEqual(["/cloud/service/health", "/cloud/service/errors", "/cloud/service/request", "/cloud/service/diagnostics"]);
    for (const page of service?.pages ?? []) expect(page.requires).toEqual({ access: "service:read", flag: "observe.screens" });
    for (const code of observeHealthGet.refusals) expect(content.refusals[code], code).toBeTruthy();
  });
});
