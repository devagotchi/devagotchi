import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { opsCallGet, opsTokensGet, opsToolListsGet } from "../../../../api/generated/ops.ts";
import TokensView from "./TokensView.svelte";
import { content } from "./content.ts";
import { call, empty, lists, notKept, signedOut, tokens, unavailable } from "./fixtures.ts";
import { meta } from "../meta.ts";

const all = tokens.total.text_tokens + tokens.total.visual_tokens;

describe("TokensView", () => {
  it("says it is measuring", () => {
    render(TokensView, { view: { kind: "loading" } });
    expect(screen.getByRole("status").textContent).toBe(content.loading);
    expect(screen.getByRole("heading", { level: 1 }).textContent).toBe(content.title);
  });

  it("explains a refusal and offers its next page as a button", async () => {
    const onnext = vi.fn();
    render(TokensView, { view: { kind: "refused", error: signedOut }, onnext });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(content.refusals.sign_in_required?.title);
    expect(alert.textContent).toContain(signedOut.message);
    await userEvent.click(within(alert).getByRole("button", { name: content.refusals.sign_in_required?.action }));
    expect(onnext).toHaveBeenCalledWith(signedOut.next);
  });

  it("reads out a next that is words, and offers to try again", async () => {
    const onretry = vi.fn();
    render(TokensView, { view: { kind: "refused", error: unavailable }, onretry });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(unavailable.next);
    await userEvent.click(within(alert).getByRole("button", { name: content.refusals.issuer_unavailable?.action }));
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("shows the window's totals, each tool's share of the tokens, the sessions and both lists", () => {
    render(TokensView, { view: { kind: "shown", tokens, lists } });
    expect(screen.getByText(content.number(tokens.total.text_tokens))).toBeTruthy();
    expect(screen.getByText(content.summary.kept(tokens.kept))).toBeTruthy();
    const split = screen.getByRole("meter", { name: content.summary.split });
    expect(split.getAttribute("aria-valuetext")).toBe(content.summary.textShare(tokens.total.text_tokens, all));

    const tools = screen.getByRole("table", { name: content.tools.caption });
    expect(within(tools).getAllByRole("row")).toHaveLength(tokens.tools.length + 1);
    const readFile = within(tools).getByRole("meter", { name: "read_file" });
    expect(readFile.getAttribute("aria-valuemax")).toBe(String(all));
    expect(readFile.getAttribute("aria-valuetext")).toBe(content.tokens(3_200));
    expect(within(tools).getByText(content.failed(1))).toBeTruthy();

    const sessions = screen.getByRole("table", { name: content.sessions.caption });
    expect(within(sessions).getAllByRole("row")).toHaveLength(tokens.sessions.length + 1);
    expect(sessions.textContent).toContain(content.sessions.none);
    expect(sessions.textContent).toContain("4f0c2a9e71b3");

    const surfaces = screen.getByRole("table", { name: content.lists.caption });
    expect(surfaces.textContent).toContain(content.surfaces.hub);
    expect(surfaces.textContent).toContain(content.surfaces.local);
    expect(surfaces.textContent).toContain(content.number(31_231));
  });

  it("offers the hub's windows and sums again over the one chosen", async () => {
    const onwindow = vi.fn();
    render(TokensView, { view: { kind: "shown", tokens, lists }, onwindow });
    const select = screen.getByRole("combobox", { name: content.window.label }) as HTMLSelectElement;
    expect([...select.options].map((option) => option.value)).toEqual(tokens.windows.map(String));
    expect(select.value).toBe("24");
    await userEvent.selectOptions(select, "168");
    expect(onwindow).toHaveBeenCalledWith(168);
  });

  it("says when nothing was called in the window and where to connect an app", () => {
    render(TokensView, { view: { kind: "shown", tokens: empty, lists } });
    expect(screen.getByText(content.empty.title)).toBeTruthy();
    expect(screen.getByRole("link", { name: content.empty.next }).getAttribute("href")).toBe(content.paths.connect);
    expect(screen.queryByRole("table", { name: content.tools.caption })).toBeNull();
    // The lists cost the same whether or not anything was called.
    expect(screen.getByRole("table", { name: content.lists.caption })).toBeTruthy();
  });

  it("opens a call from the newest calls", async () => {
    const onopen = vi.fn();
    render(TokensView, { view: { kind: "shown", tokens, lists }, onopen });
    const recent = screen.getByRole("table", { name: content.recent.caption });
    expect(within(recent).getAllByRole("row")).toHaveLength(tokens.recent.length + 1);
    const [newest] = tokens.recent;
    if (!newest) throw new Error("the fixture has calls");
    await userEvent.click(
      within(recent).getByRole("button", { name: content.recent.openLabel(newest.tool, content.time(newest.at)) }),
    );
    expect(onopen).toHaveBeenCalledWith(newest.seq);
  });

  it("shows a call's arguments, answer and cost, and closes it", async () => {
    const onclose = vi.fn();
    render(TokensView, { view: { kind: "shown", tokens, lists, call: { kind: "shown", detail: call } }, onclose });
    expect(screen.getByRole("heading", { name: content.call.title(call.tool) })).toBeTruthy();
    expect(screen.getByText(call.arguments as string)).toBeTruthy();
    // Exactly as kept, its spaces and all.
    expect(document.body.textContent).toContain(call.output);
    expect(screen.getByText(content.duration(call.cost.duration_ms))).toBeTruthy();
    // The hops' times stand beside the tokens, under the id the call's log lines carry (D4).
    const hops = screen.getByRole("table", { name: content.call.hopsCaption });
    expect(within(hops).getAllByRole("row")).toHaveLength(call.hops.length + 1);
    expect(hops.textContent).toContain("50.0 ms");
    expect(document.body.textContent).toContain(call.request_id);
    await userEvent.click(screen.getByRole("button", { name: content.call.close }));
    expect(onclose).toHaveBeenCalledOnce();
  });

  it("says when the hub no longer keeps a call, and goes back to the list", async () => {
    const onclose = vi.fn();
    render(TokensView, { view: { kind: "shown", tokens, lists, call: { kind: "refused", seq: 12, error: notKept } }, onclose });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(content.refusals.call_not_kept?.title);
    await userEvent.click(within(alert).getByRole("button", { name: content.refusals.call_not_kept?.action }));
    expect(onclose).toHaveBeenCalledOnce();
  });

  it("has words for every refusal the three endpoints declare", () => {
    for (const code of [...opsTokensGet.refusals, ...opsToolListsGet.refusals, ...opsCallGet.refusals]) {
      expect(content.refusals[code], code).toBeTruthy();
    }
  });

  it("is a tab of its domain's navigation", () => {
    expect(meta.tabs.tokens.label).toBeTruthy();
  });
});
