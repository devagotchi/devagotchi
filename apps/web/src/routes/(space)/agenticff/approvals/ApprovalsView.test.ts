import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterEach, describe, expect, it, vi } from "vitest";
import { ApiError, CALL_REFUSALS } from "../../../../api/call.ts";
import { agenticffApprovalDecide, agenticffApprovalsList, agenticffStandingRevoke } from "../../../../api/generated/agenticff.ts";
import ApprovalsView from "./ApprovalsView.svelte";
import { content } from "./content.ts";
import {
  afterRestart,
  afterStop,
  build,
  cleanUp,
  deploy,
  full,
  migrate,
  NOW,
  nothing,
  nothingWaits,
  reload,
  restart,
  restartAgain,
  restartChanged,
  tests,
  withLongStep,
} from "./fixtures.ts";
import { boardsOf, changedOf, keyOf, ordered, placed, remember, reread, suggestionFor, linkedOf, type ApprovalsState } from "./state.ts";

const shown = (answer: typeof full, changed: string[] = []): ApprovalsState => ({ kind: "shown", answer, changed });
const card = (approval: { project: string; id: string }) => {
  const found = document.getElementById(keyOf(approval));
  if (!found) throw new Error(`no card for ${keyOf(approval)}`);
  return found;
};

afterEach(() => {
  vi.restoreAllMocks();
});

describe("ApprovalsView", () => {
  it("shows what waits oldest first, each with what, why, how to undo, who asked, when and on which board", () => {
    render(ApprovalsView, { view: shown(full) });
    const cards = screen.getAllByRole("article");
    expect(cards.map((each) => each.id)).toEqual(["dabo-t-31", "site-t-12", "site-t-40"]);
    const first = within(cards[0]!);
    expect(first.getByRole("heading", { level: 3, name: restart.title })).toBeTruthy();
    expect(first.getByText(restart.parts!.what).closest("pre")).toBeTruthy();
    expect(first.getByText(restart.parts!.why)).toBeTruthy();
    expect(first.getByText(restart.parts!.undo)).toBeTruthy();
    expect(first.getByText(content.card.asks("codex"))).toBeTruthy();
    expect(first.getByText(content.card.board("dabo"))).toBeTruthy();
    expect(first.getByText("asked 12 minutes ago")).toBeTruthy();
    expect(first.getByText(content.card.kind("restart", "lab"))).toBeTruthy();
    expect(within(cards[1]!).getByText(content.card.asks("ai"))).toBeTruthy();
    expect(screen.getByText(content.waiting.count(3))).toBeTruthy();
  });

  it("answers with one tap: Approve is the main action, Deny beside it", async () => {
    const ondecide = vi.fn();
    render(ApprovalsView, { view: shown(full), ondecide });
    const first = within(card(restart));
    await userEvent.click(first.getByRole("button", { name: content.card.approve }));
    await userEvent.click(within(card(deploy)).getByRole("button", { name: content.card.deny }));
    expect(ondecide.mock.calls).toEqual([
      [restart, "approve"],
      [deploy, "deny"],
    ]);
  });

  it("never gives approve always with one stray tap: it opens a step that says what it covers first", async () => {
    const ondecide = vi.fn();
    render(ApprovalsView, { view: shown(full), ondecide });
    const deployCard = within(card(deploy));
    expect(deployCard.queryByRole("button", { name: content.always.confirm })).toBeNull();
    const open = deployCard.getByRole("button", { name: content.always.open });
    expect(open.getAttribute("aria-expanded")).toBe("false");
    await userEvent.click(open);
    expect(open.getAttribute("aria-expanded")).toBe("true");
    expect(ondecide).not.toHaveBeenCalled();
    expect(deployCard.getByText(content.always.body("site"))).toBeTruthy();
    await userEvent.click(deployCard.getByRole("button", { name: content.always.cancel }));
    expect(deployCard.queryByRole("button", { name: content.always.confirm })).toBeNull();
    await userEvent.click(open);
    await userEvent.click(deployCard.getByRole("button", { name: content.always.confirm }));
    expect(ondecide).toHaveBeenCalledExactlyOnceWith(deploy, "always");
  });

  it("shows a description that does not read one way whole, and offers no always for it", () => {
    render(ApprovalsView, { view: shown(full) });
    const clean = within(card(cleanUp));
    expect(clean.getByText(content.card.whole)).toBeTruthy();
    expect(clean.getByText(/I am not sure every cache can be rebuilt quickly/)).toBeTruthy();
    expect(clean.queryByText(content.card.what)).toBeNull();
    expect(clean.queryByRole("button", { name: content.always.open })).toBeNull();
    expect(clean.getByRole("button", { name: content.card.approve })).toBeTruthy();
  });

  it("keeps a long exact step whole, and offers always only where the hub allows it", () => {
    render(ApprovalsView, { view: shown(withLongStep) });
    const step = within(card(migrate)).getByText(migrate.parts!.what);
    expect(step.textContent).toBe(migrate.parts!.what);
    expect(within(card(migrate)).queryByRole("button", { name: content.always.open })).toBeNull();
  });

  it("scrolls to and lights the card a link points at, and moves the focus there", () => {
    const before = Element.prototype.scrollIntoView;
    const scrolled = vi.fn();
    Element.prototype.scrollIntoView = scrolled;
    try {
      render(ApprovalsView, { view: shown(full), linked: keyOf(deploy) });
      const target = card(deploy);
      expect(target.dataset.linked).toBe("true");
      expect(card(restart).dataset.linked).toBeUndefined();
      expect(scrolled).toHaveBeenCalledOnce();
      expect(scrolled.mock.contexts[0]).toBe(target);
      expect(document.activeElement).toBe(target);
    } finally {
      Element.prototype.scrollIntoView = before;
    }
  });

  it("says when a link points at a request that no longer waits", () => {
    render(ApprovalsView, { view: shown(afterRestart), linked: keyOf(restart) });
    expect(screen.getByText(content.waiting.gone.title)).toBeTruthy();
  });

  it("shows a request that changed since it was seen first, and asks for it to be read again before it is answered", async () => {
    const onreread = vi.fn();
    render(ApprovalsView, { view: shown(restartChanged, [keyOf(restart)]), onreread });
    expect(screen.getAllByRole("article")[0]!.id).toBe(keyOf(restart));
    const changed = within(card(restart));
    expect(changed.getByText(content.card.changed.title)).toBeTruthy();
    expect(changed.getByText("sudo systemctl restart nginx postgresql")).toBeTruthy();
    expect(changed.queryByRole("button", { name: content.card.approve })).toBeNull();
    await userEvent.click(changed.getByRole("button", { name: content.card.changed.action }));
    expect(onreread).toHaveBeenCalledExactlyOnceWith(keyOf(restart));
  });

  it("puts a decision's outcome where its card was", () => {
    render(ApprovalsView, {
      view: shown(afterRestart),
      outcome: { kind: "decided", key: keyOf(restart), index: 0, project: "dabo", title: restart.title, choice: "approve" },
    });
    const places = screen.getAllByRole("listitem");
    expect(within(places[0]!).getByRole("status").textContent).toContain(content.decided.approve);
    expect(within(places[0]!).getByText(restart.title)).toBeTruthy();
    expect(screen.queryByText(content.waiting.gone.title)).toBeNull();
  });

  it("shows the hub's refusal in the hub's words: inside the card that still waits, or in the place of one that left", () => {
    const { unmount } = render(ApprovalsView, {
      view: shown(full),
      outcome: {
        kind: "not-decided",
        key: keyOf(deploy),
        index: 1,
        title: deploy.title,
        error: new ApiError("cannot_always", "You set deploys to always ask you.", undefined, 409),
      },
    });
    const alert = within(card(deploy)).getByRole("alert");
    expect(alert.textContent).toContain(content.refusals.cannot_always);
    expect(alert.textContent).toContain("You set deploys to always ask you.");
    unmount();
    render(ApprovalsView, {
      view: shown(afterRestart),
      outcome: {
        kind: "not-decided",
        key: keyOf(restart),
        index: 0,
        title: restart.title,
        error: new ApiError("already_decided", "It was approved a minute ago, from a phone.", undefined, 409),
      },
    });
    const place = within(screen.getAllByRole("listitem")[0]!).getByRole("alert");
    expect(place.textContent).toContain(content.refusals.already_decided);
    expect(place.textContent).toContain(restart.title);
  });

  it("waits while an answer is sent: no second answer to the same card", () => {
    render(ApprovalsView, { view: shown(full), busy: { key: keyOf(restart), choice: "approve" } });
    const sending = within(card(restart));
    expect(sending.getByRole("button", { name: content.card.approve }).getAttribute("aria-busy")).toBe("true");
    expect((sending.getByRole("button", { name: content.card.deny }) as HTMLButtonElement).disabled).toBe(true);
    expect((within(card(deploy)).getByRole("button", { name: content.card.approve }) as HTMLButtonElement).disabled).toBe(false);
  });

  it("lists the steps approved ahead of time board by board, each stopped at once", async () => {
    const onstop = vi.fn();
    render(ApprovalsView, { view: shown(full), onstop });
    const site = within(screen.getByRole("list", { name: content.ahead.list("site") }));
    expect(site.getByText(tests.what)).toBeTruthy();
    expect(site.getByText(content.ahead.granted(tests.granted_at, NOW, "alex"))).toBeTruthy();
    expect(site.getByText("ends in 27 days")).toBeTruthy();
    const dabo = within(screen.getByRole("list", { name: content.ahead.list("dabo") }));
    expect(dabo.getByText("ends in 5 hours").dataset.soon).toBe("true");
    await userEvent.click(dabo.getByRole("button", { name: content.ahead.stop }));
    expect(onstop).toHaveBeenCalledExactlyOnceWith(reload);
  });

  it("says a step was stopped, in its board, or above the boards when it was the board's last", () => {
    const { unmount } = render(ApprovalsView, {
      view: shown(afterStop),
      outcome: { kind: "stopped", project: "site", id: tests.id, what: tests.what },
    });
    expect(screen.getByRole("status").textContent).toContain(content.ahead.stopped);
    unmount();
    render(ApprovalsView, {
      view: shown(full),
      outcome: { kind: "not-stopped", project: "site", id: tests.id, what: tests.what, error: new ApiError("unknown_standing", "It was stopped already.", undefined, 404) },
    });
    expect(screen.getByRole("alert").textContent).toContain(content.refusals.unknown_standing);
  });

  it("offers what the person keeps approving, and says so on the card that asks for it now", () => {
    render(ApprovalsView, { view: shown(full) });
    const worth = within(screen.getByRole("list", { name: content.ahead.worth.list("site") }));
    expect(worth.getByText(build.what)).toBeTruthy();
    expect(worth.getByText(content.ahead.worth.kept(6))).toBeTruthy();
    expect(within(card(restart)).getByText(content.card.keeps(restartAgain.approved))).toBeTruthy();
    expect(within(card(deploy)).queryByText(/never denied it/)).toBeNull();
  });

  it("when nothing waits, says where agents ask and offers to be asked on the phone", async () => {
    const onpage = vi.fn();
    render(ApprovalsView, { view: shown(nothing), onpage });
    expect(screen.queryAllByRole("article")).toHaveLength(0);
    expect(screen.getByText(content.empty.title)).toBeTruthy();
    expect(screen.getByText(content.ahead.none)).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: content.empty.action }));
    expect(onpage).toHaveBeenCalledExactlyOnceWith(content.empty.path);
  });

  it("when nothing waits, still lists what runs ahead of time", () => {
    render(ApprovalsView, { view: shown(nothingWaits) });
    expect(screen.getByText(content.empty.title)).toBeTruthy();
    expect(screen.getByRole("list", { name: content.ahead.list("dabo") })).toBeTruthy();
  });

  it("reads in the cards' own shape, and says when it could not read, with the hub's words and a way on", async () => {
    const { unmount } = render(ApprovalsView, { view: { kind: "loading" } });
    expect(screen.getByRole("status").textContent).toBe(content.loading);
    unmount();
    const onretry = vi.fn();
    const onpage = vi.fn();
    render(ApprovalsView, {
      view: { kind: "refused", error: new ApiError("sign_in_required", "Sign in to see what waits for you.", "/auth/login", 401) },
      onretry,
      onpage,
    });
    expect(screen.getByRole("alert").textContent).toContain(content.refusals.sign_in_required);
    await userEvent.click(screen.getByRole("button", { name: content.next.sign_in_required! }));
    await userEvent.click(screen.getByRole("button", { name: content.retry }));
    expect(onpage).toHaveBeenCalledExactlyOnceWith("/auth/login");
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("keeps the list it read when a later reading fails, and says it is not up to date", () => {
    render(ApprovalsView, { view: { kind: "shown", answer: full, changed: [], stale: new ApiError(CALL_REFUSALS.unreachable, "Failed to fetch", undefined, 0) } });
    expect(screen.getByText(content.stale)).toBeTruthy();
    expect(screen.getAllByRole("article")).toHaveLength(3);
  });

  it("has a title for every refusal its endpoints declare, and never names the product", () => {
    for (const endpoint of [agenticffApprovalsList, agenticffApprovalDecide, agenticffStandingRevoke]) {
      for (const code of endpoint.refusals) expect(content.refusals[code], `${endpoint.name}: ${code}`).toBeTruthy();
    }
    for (const code of Object.values(CALL_REFUSALS)) expect(content.refusals[code], code).toBeTruthy();
    const words = JSON.stringify(content, (_, value: unknown) => (typeof value === "function" ? String(value) : value));
    expect(words).not.toMatch(/devagotchi|agenticff/i);
  });
});

describe("approvals state", () => {
  it("remembers each request as it was first seen, and finds one that changed until it is read again", () => {
    let seen = remember({}, full);
    expect(changedOf(seen, full)).toEqual([]);
    seen = remember(seen, restartChanged);
    expect(changedOf(seen, restartChanged)).toEqual([keyOf(restart)]);
    seen = reread(seen, restartChanged, keyOf(restart));
    expect(changedOf(seen, restartChanged)).toEqual([]);
    expect(Object.keys(remember(seen, afterRestart))).toEqual([keyOf(deploy), keyOf(cleanUp)]);
  });

  it("orders a changed request first, then oldest first", () => {
    expect(ordered(full.waiting, [keyOf(cleanUp)]).map(keyOf)).toEqual([keyOf(cleanUp), keyOf(restart), keyOf(deploy)]);
  });

  it("places a decision's outcome where its card was, and inside a card that is still there", () => {
    const outcome = { kind: "decided" as const, key: keyOf(deploy), index: 1, project: "site", title: deploy.title, choice: "approve" as const };
    expect(placed([restart, cleanUp], outcome).map((item) => item.kind)).toEqual(["card", "outcome", "card"]);
    expect(placed([restart], { ...outcome, index: 7 }).map((item) => item.kind)).toEqual(["card", "outcome"]);
    expect(placed(full.waiting, outcome).map((item) => item.kind)).toEqual(["card", "card", "card"]);
  });

  it("groups what runs ahead of time and what is worth it by board", () => {
    expect(boardsOf(full)).toEqual([
      { project: "site", standing: [tests], suggestions: [build] },
      { project: "dabo", standing: [reload], suggestions: [restartAgain] },
    ]);
    expect(suggestionFor(restart, full.suggestions)).toBe(restartAgain);
    expect(suggestionFor(cleanUp, full.suggestions)).toBeUndefined();
  });

  it("reads the card a link points at from the address", () => {
    expect(linkedOf("#site-t-12")).toBe("site-t-12");
    expect(linkedOf("#my%20board-t-1")).toBe("my board-t-1");
    expect(linkedOf("")).toBeUndefined();
    expect(linkedOf("#")).toBeUndefined();
  });
});
