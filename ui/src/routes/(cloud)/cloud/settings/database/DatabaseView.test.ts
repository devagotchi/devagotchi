import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { databaseGet, databaseVaultGet } from "../../../../../api/generated/database.ts";
import { sections } from "../../../sections.ts";
import DatabaseView from "./DatabaseView.svelte";
import { database as t } from "./content.ts";
import { emptyVault, healthy, kept, nextStart, noVector, notPermitted, refused, strained, unavailable } from "./fixtures.ts";
import { crowded, standing } from "./state.ts";

describe("DatabaseView", () => {
  it("draws the figures, pgvector's version, the server and every history up to date", () => {
    render(DatabaseView, { view: { kind: "shown", answer: healthy }, vault: { kind: "shown", answer: kept } });
    expect(screen.getByText(t.figures.sizeText(healthy.server.size_bytes))).toBeTruthy();
    expect(screen.getByText(t.figures.connectionsText(7, 50))).toBeTruthy();
    expect(screen.getByText(t.vector.present("1.0.0"))).toBeTruthy();
    expect(screen.getByText(t.status.healthy)).toBeTruthy();
    expect(screen.getByText(healthy.server.version)).toBeTruthy();
    expect(screen.getByText(t.server.wallsYes)).toBeTruthy();
    expect(screen.getAllByText(t.histories.upToDate)).toHaveLength(3);
    expect(screen.getByText(t.histories.kinds.hub ?? "")).toBeTruthy();
    expect(screen.queryByText(t.vector.turnsOff)).toBeNull();
  });

  it("says why pgvector is missing, what to do, and what is turned off without it", () => {
    const { unmount } = render(DatabaseView, { view: { kind: "shown", answer: noVector }, vault: { kind: "shown", answer: kept } });
    expect(screen.getByText(t.vector.missing.not_offered?.title ?? "")).toBeTruthy();
    expect(screen.getByText(t.status.noVector)).toBeTruthy();
    expect(screen.getByText(t.vector.turnsOff)).toBeTruthy();
    expect(screen.getByText(t.vector.features.search_by_meaning ?? "")).toBeTruthy();
    unmount();
    render(DatabaseView, { view: { kind: "shown", answer: notPermitted }, vault: { kind: "shown", answer: kept } });
    expect(screen.getByText(t.vector.missing.not_permitted?.title ?? "")).toBeTruthy();
    expect(screen.getByText('permission denied to create extension "vector"')).toBeTruthy();
  });

  it("has words for every reason pgvector can be missing", () => {
    for (const code of ["not_offered", "not_permitted", "not_loadable", "refused", "next_start"]) {
      expect(t.vector.missing[code]?.title, code).toBeTruthy();
    }
    render(DatabaseView, { view: { kind: "shown", answer: nextStart }, vault: { kind: "shown", answer: emptyVault } });
    expect(screen.getByText(t.vector.missing.next_start?.title ?? "")).toBeTruthy();
  });

  it("warns when the connections are near the limit, the server only reads, and a newer version changed the tables", () => {
    expect(crowded(strained)).toBe(true);
    expect(crowded(healthy)).toBe(false);
    expect(standing(strained.histories[0]!)).toBe("ahead");
    render(DatabaseView, { view: { kind: "shown", answer: strained }, vault: { kind: "shown", answer: kept } });
    expect(screen.getByText(t.connections.full)).toBeTruthy();
    expect(screen.getByText(t.server.readOnlyYes)).toBeTruthy();
    expect(screen.getAllByText(t.status.readOnly)).toHaveLength(2);
    expect(screen.getByText(t.histories.ahead)).toBeTruthy();
    expect(screen.getByText(t.histories.aheadBody(80, 78))).toBeTruthy();
  });

  it("lists each secret by what it is, what for, who keeps it and its hint, never a value", () => {
    render(DatabaseView, { view: { kind: "shown", answer: healthy }, vault: { kind: "shown", answer: kept } });
    const table = screen.getByRole("table", { name: t.vault.label });
    const rows = within(table).getAllByRole("row");
    expect(rows).toHaveLength(kept.secrets.length + 1);
    expect(within(table).getByText(t.vault.what.connection_key ?? "")).toBeTruthy();
    expect(within(table).getByText("4f2a")).toBeTruthy();
    expect(within(table).getAllByText(t.vault.notRecorded).length).toBe(2);
    expect(within(table).getByText(t.vault.domains.providers ?? "")).toBeTruthy();
    expect(screen.getByText(t.vault.count(kept.secrets.length))).toBeTruthy();
    expect(screen.getByText(`${t.vault.customers} ${t.vault.sessions}`)).toBeTruthy();
  });

  it("says when nothing is kept locked, and shows each read's refusal on its own with a way to try again", async () => {
    const onretry = vi.fn();
    const { unmount } = render(DatabaseView, { view: { kind: "shown", answer: healthy }, vault: { kind: "shown", answer: emptyVault } });
    expect(screen.getByText(t.vault.empty.title)).toBeTruthy();
    unmount();
    render(DatabaseView, { view: { kind: "shown", answer: healthy }, vault: { kind: "refused", error: unavailable }, onretry });
    expect(screen.getByText(t.refusals.issuer_unavailable ?? "")).toBeTruthy();
    expect(screen.getByText(t.vector.present("1.0.0"))).toBeTruthy();
    await userEvent.click(screen.getByRole("button", { name: t.retry }));
    expect(onretry).toHaveBeenCalledOnce();
  });

  it("names a refusal in words while reading says so", () => {
    const { unmount } = render(DatabaseView, { view: { kind: "loading" }, vault: { kind: "loading" } });
    expect(screen.getAllByRole("status").length).toBeGreaterThan(0);
    unmount();
    render(DatabaseView, { view: { kind: "refused", error: refused }, vault: { kind: "refused", error: refused } });
    expect(screen.getAllByText(t.refusals.not_permitted ?? "")).toHaveLength(2);
  });

  it("is a Settings page for service:read, with words for every refusal its endpoints declare", () => {
    const settings = sections.find((section) => section.folder === "settings");
    const page = settings?.pages.find((each) => each.href === t.paths.here);
    expect(page?.requires).toEqual({ access: "service:read" });
    for (const code of [...databaseGet.refusals, ...databaseVaultGet.refusals]) expect(t.refusals[code], code).toBeTruthy();
    expect(databaseGet.needs).toBe("service:read");
    expect(databaseVaultGet.needs).toBe("service:read");
  });
});
