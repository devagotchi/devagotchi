import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { ApiError } from "../../../api/call.ts";
import { agenticffBoardsList } from "../../../api/generated/agenticff.ts";
import { content } from "./content.ts";
import { busy, calm, none, NOW } from "./fixtures.ts";
import ProjectsView from "./ProjectsView.svelte";
import { agentsOf, freshnessOf, waitingOf } from "./state.ts";

const shown = (answer = busy, now = NOW) => ({ view: { kind: "shown" as const, answer }, now });
const words = (element: Element | null) => element?.textContent?.replace(/\s+/g, " ").trim() ?? "";

describe("ProjectsView", () => {
  it("says it is reading the boards, in the page's shape", () => {
    render(ProjectsView, { view: { kind: "loading" }, now: NOW });
    expect(screen.getByRole("status").textContent).toBe(content.loading);
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(content.title);
  });

  it("puts what waits for the person first, with a button to answer it", async () => {
    const onpage = vi.fn();
    render(ProjectsView, { ...shown(), onpage });
    expect(waitingOf(busy)).toBe(3);
    const headings = screen.getAllByRole("heading", { level: 2 }).map((heading) => heading.textContent);
    expect(headings[0]).toBe(content.waiting.title(3));
    await userEvent.click(screen.getByRole("button", { name: content.waiting.action }));
    expect(onpage).toHaveBeenCalledWith(content.paths.approvals);
  });

  it("says so calmly when nothing waits", () => {
    render(ProjectsView, shown(calm));
    expect(screen.getByText(content.waiting.none)).toBeTruthy();
    expect(screen.queryByRole("button", { name: content.waiting.action })).toBeNull();
    expect(screen.getByText(content.agents.empty)).toBeTruthy();
  });

  it("lists every agent at work across the boards, a lapsed lease first and said plainly", () => {
    render(ProjectsView, shown());
    const list = screen.getByRole("list", { name: content.agents.label });
    const rows = within(list).getAllByRole("listitem");
    expect(rows).toHaveLength(4);
    const first = rows[0]?.querySelector("[data-holder]");
    expect(first?.getAttribute("data-state")).toBe("lapsed");
    expect(words(rows[0] ?? null)).toContain(content.agents.lapsed("2 min ago"));
    expect(words(rows[0] ?? null)).toContain(content.agents.onBoard("Website"));
    expect(words(rows[1] ?? null)).toContain(content.agents.live("12 s ago"));
    expect(words(rows[3] ?? null)).toContain(content.agents.silent);
    const link = within(rows[1] as HTMLElement).getByRole("link", { name: /Checkout page loads twice/ });
    expect(link.getAttribute("href")).toBe("/agenticff/ticket?project=shop&id=shop-12");
    expect(words(link)).toBe(`${content.ticketId("shop-12")} Checkout page loads twice`);
  });

  it("counts each heartbeat on the hub's clock as it ages", () => {
    render(ProjectsView, shown(busy, NOW + 20_000));
    const claude = screen.getByText(content.agents.live("32 s ago"));
    expect(claude.tagName).toBe("TIME");
    expect(claude.getAttribute("datetime")).toBe(new Date(NOW - 12_000).toISOString());
    expect(screen.getByText(content.agents.live("1 min ago"))).toBeTruthy();
  });

  it("shows each board at a glance, opening it, and every figure opening the tickets behind it", () => {
    render(ProjectsView, shown());
    const tiles = within(screen.getByRole("list", { name: content.boards.label })).getAllByRole("listitem").filter((item) => item.dataset.project);
    expect(tiles.map((tile) => tile.dataset.project)).toEqual(["shop", "site", "lab"]);
    const shop = tiles[0] as HTMLElement;
    expect(within(shop).getByRole("link", { name: content.boards.openBoard("Shop app") }).getAttribute("href")).toBe("/agenticff/board?project=shop");
    expect(within(shop).getByText(content.boards.waiting(2))).toBeTruthy();
    const figures = within(shop).getByRole("list", { name: content.boards.figures("Shop app") });
    const working = within(figures).getByRole("link", { name: `3 ${content.boards.working}` });
    expect(working.getAttribute("href")).toBe("/agenticff/board?project=shop&state=working");
    expect(within(figures).getByRole("link", { name: `14 ${content.boards.open}` }).getAttribute("href")).toBe("/agenticff/board?project=shop");
    expect(within(figures).getByRole("link", { name: `5 ${content.boards.doneToday}` }).getAttribute("href")).toBe("/agenticff/board?project=shop&state=done");
  });

  it("teaches what a board is when there is none, with the one action that makes one", async () => {
    const onpage = vi.fn();
    render(ProjectsView, { ...shown(none), onpage });
    expect(screen.getByRole("heading", { name: content.empty.title })).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.empty.action }));
    expect(onpage).toHaveBeenCalledWith(content.paths.newProject);
  });

  it("sends someone signed out to sign in, and offers a retry for anything else", async () => {
    const onpage = vi.fn();
    const { unmount } = render(ProjectsView, {
      view: { kind: "refused", error: new ApiError("sign_in_required", "Sign in to see your boards.", "/auth/login", 401) },
      now: NOW,
      onpage,
    });
    expect(screen.getByRole("alert").textContent).toContain(content.refusals.sign_in_required);
    await userEvent.click(screen.getByRole("button", { name: content.signIn }));
    expect(onpage).toHaveBeenCalledWith(content.paths.signIn);
    unmount();
    const onretry = vi.fn();
    render(ProjectsView, { view: { kind: "refused", error: new ApiError("issuer_unavailable", "Try again.", undefined, 503) }, now: NOW, onretry });
    await userEvent.click(screen.getByRole("button", { name: content.retry }));
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("orders agents by what needs a look, and reads each one's freshness from the hub", () => {
    expect(agentsOf(busy).map((row) => `${row.board.project}/${row.agent.holder}`)).toEqual([
      "site/claude",
      "shop/claude",
      "shop/codex",
      "shop/build-bot",
    ]);
    expect(freshnessOf({ heartbeat_at: null, lease_expired: false })).toBe("silent");
    expect(freshnessOf({ heartbeat_at: NOW, lease_expired: true })).toBe("lapsed");
    expect(content.ago(NOW - 3_000, NOW)).toBe("just now");
    expect(content.ago(NOW - 2 * 3_600_000, NOW)).toBe("2 h ago");
    expect(content.ago(NOW - 3 * 86_400_000, NOW)).toBe("3 d ago");
  });

  it("has words for every refusal its endpoint declares, and its place in the navigation", async () => {
    for (const code of agenticffBoardsList.refusals) expect(content.refusals[code], `${agenticffBoardsList.name}: ${code}`).toBeTruthy();
    const { meta } = await import("./meta.ts");
    expect(meta.label).toBe("Projects");
  });

  it("never names the product in its words", () => {
    const { container } = render(ProjectsView, shown());
    expect(container.textContent).not.toMatch(/devagotchi|agenticff/i);
  });
});
