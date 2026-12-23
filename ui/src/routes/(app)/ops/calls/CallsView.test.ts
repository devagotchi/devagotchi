import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { opsDevStatsGet, opsDevStatsSet, opsDiagnosticsExport, opsTokensGet } from "../../../../api/generated/ops.ts";
import CallsView from "./CallsView.svelte";
import { content } from "./content.ts";
import { bySupport, exportFailed, made, off, on, signedOut, tokens } from "./fixtures.ts";
import { meta } from "../meta.ts";

describe("CallsView", () => {
  it("says it is reading", () => {
    render(CallsView, { view: { kind: "loading" } });
    expect(screen.getByRole("status").textContent).toBe(content.loading);
  });

  it("shows the build and its channel", () => {
    render(CallsView, { view: { kind: "shown", stats: off, tokens } });
    expect(screen.getByText(off.build)).toBeTruthy();
    expect(screen.getByText(content.about.channels.main as string)).toBeTruthy();
  });

  it("switches dev stats on for its hours, and says until when once it is on", async () => {
    const ontoggle = vi.fn();
    const { unmount } = render(CallsView, { view: { kind: "shown", stats: off, tokens }, ontoggle });
    await userEvent.click(screen.getByRole("button", { name: content.devStats.switchOn(24) }));
    expect(ontoggle).toHaveBeenCalledWith(true);
    unmount();
    render(CallsView, { view: { kind: "shown", stats: on, tokens }, ontoggle });
    expect(document.body.textContent).toContain(content.devStats.on(content.time(on.until as string)));
    await userEvent.click(screen.getByRole("button", { name: content.devStats.switchOff }));
    expect(ontoggle).toHaveBeenLastCalledWith(false);
  });

  it("shows each call's request id and every hop in milliseconds", () => {
    render(CallsView, { view: { kind: "shown", stats: on, tokens } });
    const table = screen.getByRole("table", { name: content.calls.caption });
    expect(within(table).getAllByRole("row")).toHaveLength(tokens.recent.length + 1);
    const [newest] = tokens.recent;
    if (!newest) throw new Error("the fixture has calls");
    expect(table.textContent).toContain(newest.request_id);
    expect(table.textContent).toContain("hub 20.0 ms · link 18.0 ms · machine 17.0 ms · ipc 12.0 ms · broker 11.0 ms");
  });

  it("draws the newest call's hops on one time line, each inside the one around it", () => {
    render(CallsView, { view: { kind: "shown", stats: on, tokens } });
    const [newest] = tokens.recent;
    if (!newest) throw new Error("the fixture has calls");
    const waterfall = screen.getByRole("table", { name: content.waterfall.label(newest.tool, newest.request_id ?? String(newest.seq)) });
    const names = within(waterfall)
      .getAllByRole("rowheader")
      .map((header) => header.querySelector(".words")?.textContent);
    expect(names).toEqual(["hub", "link", "machine", "ipc", "broker"]);
    expect(screen.getByText(content.waterfall.words.whole)).toBeTruthy();
  });

  it("says when someone who helps run the hub turned it on", () => {
    render(CallsView, { view: { kind: "shown", stats: bySupport, tokens } });
    expect(document.body.textContent).toContain(content.devStats.bySupport(content.time(bySupport.until as string)));
  });

  it("exports a bundle, then offers to save and share it", async () => {
    const onexport = vi.fn();
    const onsave = vi.fn();
    const onshare = vi.fn();
    const { unmount } = render(CallsView, { view: { kind: "shown", stats: on, tokens }, onexport });
    await userEvent.click(screen.getByRole("button", { name: content.export.make }));
    expect(onexport).toHaveBeenCalledOnce();
    unmount();
    render(CallsView, {
      view: { kind: "shown", stats: on, tokens, exported: { kind: "made", made, canShare: true } },
      onsave,
      onshare,
    });
    expect(document.body.textContent).toContain(content.export.made(made.name, content.bytes(made.bytes), made.redacted));
    await userEvent.click(screen.getByRole("button", { name: content.export.save }));
    expect(onsave).toHaveBeenCalledWith(made);
    await userEvent.click(screen.getByRole("button", { name: content.export.share }));
    expect(onshare).toHaveBeenCalledWith(made);
  });

  it("offers no share where the browser cannot share a file", () => {
    render(CallsView, { view: { kind: "shown", stats: on, tokens, exported: { kind: "made", made, canShare: false } } });
    expect(screen.queryByRole("button", { name: content.export.share })).toBeNull();
  });

  it("says why an export failed and offers to try again", async () => {
    const onexport = vi.fn();
    render(CallsView, { view: { kind: "shown", stats: on, tokens, exported: { kind: "refused", error: exportFailed } }, onexport });
    const alert = screen.getByRole("alert");
    expect(alert.textContent).toContain(content.refusals.export_failed?.title);
    await userEvent.click(within(alert).getByRole("button", { name: content.refusals.export_failed?.action }));
    expect(onexport).toHaveBeenCalledOnce();
  });

  it("explains a refusal and offers its next page", async () => {
    const onnext = vi.fn();
    render(CallsView, { view: { kind: "refused", error: signedOut }, onnext });
    await userEvent.click(screen.getByRole("button", { name: content.refusals.sign_in_required?.action }));
    expect(onnext).toHaveBeenCalledWith(signedOut.next);
  });

  it("has words for every refusal the four endpoints declare", () => {
    for (const code of [...opsDevStatsGet.refusals, ...opsDevStatsSet.refusals, ...opsDiagnosticsExport.refusals, ...opsTokensGet.refusals]) {
      expect(content.refusals[code], code).toBeTruthy();
    }
  });

  it("is a tab of its domain's navigation", () => {
    expect(meta.tabs.calls.label).toBeTruthy();
  });
});
