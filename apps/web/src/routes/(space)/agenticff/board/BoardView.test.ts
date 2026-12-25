import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { ApiError } from "../../../../api/call.ts";
import { agenticffBoardGet } from "../../../../api/generated/agenticff.ts";
import BoardView from "./BoardView.svelte";
import { content } from "./content.ts";
import { busy, empty, NOW } from "./fixtures.ts";
import { bucketOf, countsOf, matches, ticketsIn } from "./state.ts";

const shown = (extra: Record<string, unknown> = {}) => ({ view: { kind: "shown" as const, answer: busy }, now: NOW, project: "shop", ...extra });
const words = (element: Element | null | undefined) => element?.textContent?.replace(/\s+/g, " ").trim() ?? "";
const names = content.buckets.names;
const cardsShown = () => screen.queryAllByRole("link").filter((link) => link.dataset.ticket).map((link) => link.dataset.ticket);

describe("BoardView", () => {
  it("says it is reading the board, in the page's shape", () => {
    render(BoardView, { view: { kind: "loading" }, now: NOW });
    expect(screen.getByRole("status").textContent).toBe(content.loading);
    expect(screen.getByRole("link", { name: content.back }).getAttribute("href")).toBe(content.paths.projects);
  });

  it("shows the board's states as chips with their counts, every ticket under All", () => {
    render(BoardView, shown());
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("Shop app");
    const chips = within(screen.getByRole("tablist", { name: content.buckets.label })).getAllByRole("tab").map((tab) => tab.textContent?.trim());
    expect(chips).toEqual([
      content.buckets.tab(names.all, 8),
      content.buckets.tab(names.working, 3),
      content.buckets.tab(names.ready, 2),
      content.buckets.tab(names.blocked, 2),
      content.buckets.tab(names.done, 1),
    ]);
    expect(cardsShown()).toEqual(busy.tickets.map((ticket) => ticket.id));
  });

  it("draws a ticket card with all it needs: number, title, priority, labels, holder, repeats", () => {
    render(BoardView, shown());
    const card = screen.getAllByRole("link").find((link) => link.dataset.ticket === "shop-12") as HTMLElement;
    expect(card.getAttribute("href")).toBe("/agenticff/ticket?project=shop&id=shop-12");
    const text = words(card);
    for (const part of [
      content.ticketId("shop-12"),
      content.card.priority(0),
      names.working,
      content.card.kinds.bug as string,
      content.card.seen(3),
      "Checkout page loads twice",
      "checkout",
      "frontend",
      "claude",
      content.card.live("12 s ago"),
    ]) {
      expect(text, part).toContain(part);
    }
  });

  it("says plainly when a holder stopped answering, and what a ticket waits on", () => {
    render(BoardView, shown());
    const quiet = screen.getAllByRole("link").find((link) => link.dataset.ticket === "shop-9");
    expect(words(quiet)).toContain(content.card.lapsed("14 min ago"));
    expect(quiet?.querySelector("[data-state]")?.getAttribute("data-state")).toBe("lapsed");
    const refunds = screen.getAllByRole("link").find((link) => link.dataset.ticket === "shop-17");
    expect(words(refunds)).toContain(content.card.blockedBy(["shop-12", "shop-15"]));
    expect(content.card.blockedBy(["shop-12", "shop-15"])).toBe("Waits on #shop-12 and #shop-15");
  });

  it("shows one state's tickets when its chip is chosen", async () => {
    render(BoardView, shown());
    await userEvent.click(screen.getByRole("tab", { name: content.buckets.tab(names.blocked, 2) }));
    expect(cardsShown()).toEqual(["shop-16", "shop-17"]);
    expect(screen.getByRole("list", { name: content.buckets.list(names.blocked) })).toBeTruthy();
    await userEvent.click(screen.getByRole("tab", { name: content.buckets.tab(names.done, 1) }));
    expect(cardsShown()).toEqual(["shop-8"]);
  });

  it("opens on the state the address chose", () => {
    render(BoardView, shown({ filter: "working" }));
    expect(screen.getByRole("tab", { selected: true }).textContent?.trim()).toBe(content.buckets.tab(names.working, 3));
    expect(cardsShown()).toEqual(["shop-12", "shop-15", "shop-9"]);
  });

  it("finds tickets by number, title or label, and counts only those", async () => {
    render(BoardView, shown());
    const box = screen.getByRole("searchbox", { name: content.search.label });
    await userEvent.type(box, "frontend");
    expect(cardsShown()).toEqual(["shop-12", "shop-16", "shop-20"]);
    expect(screen.getByRole("tab", { name: content.buckets.tab(names.working, 1) })).toBeTruthy();
    await userEvent.clear(box);
    await userEvent.type(box, "#shop-2");
    expect(cardsShown()).toEqual(["shop-20", "shop-21"]);
    await userEvent.clear(box);
    await userEvent.type(box, "receipt");
    expect(cardsShown()).toEqual(["shop-15"]);
  });

  it("says when nothing matches, and clears the search in one press", async () => {
    render(BoardView, shown({ search: "invoices" }));
    expect(screen.getByText(content.search.nothing("invoices"))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.search.clear }));
    expect(cardsShown()).toHaveLength(8);
  });

  it("shows only the tickets the person holds when they ask, counts included", async () => {
    const mine = { ...busy, you: "claude" };
    expect(countsOf(mine.tickets, "", "claude").all).toBe(mine.tickets.filter((card) => card.holder === "claude").length);
    expect(ticketsIn(mine.tickets, "all", "", "claude").every((card) => card.holder === "claude")).toBe(true);
    expect(ticketsIn(mine.tickets, "all", "").length).toBe(mine.tickets.length);
    render(BoardView, { view: { kind: "shown", answer: mine }, now: NOW, project: "shop" });
    const all = () => screen.getAllByRole("listitem").filter((item) => item.closest("ul.cards")).length;
    const before = all();
    await userEvent.click(screen.getByRole("switch", { name: content.mine.label }));
    expect(all()).toBe(countsOf(mine.tickets, "", "claude").all);
    expect(all()).toBeLessThan(before);
  });

  it("teaches what fills an empty board", () => {
    render(BoardView, { view: { kind: "shown", answer: empty }, now: NOW, project: "lab" });
    expect(screen.getByText(content.buckets.empty.all)).toBeTruthy();
  });

  it("sends the person to the approvals that wait on this board", async () => {
    const onpage = vi.fn();
    render(BoardView, shown({ onpage }));
    expect(screen.getByText(content.waiting.title(2))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.waiting.action }));
    expect(onpage).toHaveBeenCalledWith(content.paths.approvals);
  });

  it("asks which board when the address names none", async () => {
    const onpage = vi.fn();
    render(BoardView, { view: { kind: "missing" }, now: NOW, onpage });
    expect(screen.getByText(content.missing.title)).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.missing.action }));
    expect(onpage).toHaveBeenCalledWith(content.paths.projects);
  });

  it("says why it could not read, with the way on: sign in back to this board, all projects, or retry", async () => {
    const onpage = vi.fn();
    const onretry = vi.fn();
    const refused = (code: string) => ({ view: { kind: "refused" as const, error: new ApiError(code, `The hub said ${code}.`, undefined, 400) }, now: NOW, project: "shop", onpage, onretry });
    let shownNow = render(BoardView, refused("sign_in_required"));
    expect(screen.getByRole("alert").textContent).toContain(content.refusals.sign_in_required);
    await userEvent.click(screen.getByRole("button", { name: content.signIn }));
    expect(onpage).toHaveBeenLastCalledWith("/auth/login?return_to=%2Fagenticff%2Fboard%3Fproject%3Dshop");
    shownNow.unmount();
    shownNow = render(BoardView, refused("unknown_board"));
    await userEvent.click(screen.getByRole("button", { name: content.missing.action }));
    expect(onpage).toHaveBeenLastCalledWith(content.paths.projects);
    shownNow.unmount();
    render(BoardView, refused("issuer_unavailable"));
    expect(screen.getByText("The hub said issuer_unavailable.")).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.retry }));
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("puts each ticket in one state, as the hub counts them", () => {
    expect(busy.tickets.map(bucketOf)).toEqual(["working", "working", "working", "blocked", "blocked", "ready", "ready", "done"]);
    expect(countsOf(busy.tickets, "")).toEqual({ all: 8, working: 3, ready: 2, blocked: 2, done: 1 });
    expect(ticketsIn(busy.tickets, "ready", "").map((card) => card.id)).toEqual(["shop-20", "shop-21"]);
    expect(matches(busy.tickets[0]!, "CHECKOUT")).toBe(true);
    expect(matches(busy.tickets[0]!, "   ")).toBe(true);
  });

  it("has words for every refusal its endpoint declares, and never names the product", () => {
    for (const code of agenticffBoardGet.refusals) expect(content.refusals[code], `${agenticffBoardGet.name}: ${code}`).toBeTruthy();
    const { container } = render(BoardView, shown());
    expect(container.textContent).not.toMatch(/devagotchi|agenticff/i);
  });
});
