import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { afterAll, beforeAll, describe, expect, it, vi } from "vitest";
import { siteSearchGet, siteVerificationSet } from "../../../../../api/generated/site.ts";
import { content as t } from "./content.ts";
import { fixtures } from "./fixtures.ts";
import SearchView from "./SearchView.svelte";
import { changesOf, checkLines, sentOf } from "./state.ts";

// jsdom has no showModal(): open and close only set the attribute, as the browser does.
const original = { showModal: HTMLDialogElement.prototype.showModal, close: HTMLDialogElement.prototype.close };
beforeAll(() => {
  HTMLDialogElement.prototype.showModal = function (this: HTMLDialogElement) {
    this.setAttribute("open", "");
  };
  HTMLDialogElement.prototype.close = function (this: HTMLDialogElement) {
    this.removeAttribute("open");
  };
});
afterAll(() => {
  HTMLDialogElement.prototype.showModal = original.showModal;
  HTMLDialogElement.prototype.close = original.close;
});

const GOOGLE = "a1B2c3D4e5F6g7H8i9J0_k-LmNoPqRsTuVwXyZ01234";

describe("Site › Search", () => {
  it("says where to get each code and links each search engine, the sitemap and the robots rules", () => {
    render(SearchView, { view: { kind: "shown", answer: fixtures.ships } });
    expect(screen.getByRole("textbox", { name: t.verification.google.label })).toBeTruthy();
    expect(screen.getByRole("textbox", { name: t.verification.bing.label })).toBeTruthy();
    expect(screen.getByRole("link", { name: t.verification.google.link }).getAttribute("href")).toBe(t.verification.google.href);
    expect(screen.getByRole("link", { name: t.verification.bing.link }).getAttribute("href")).toBe(t.verification.bing.href);
    expect(screen.getByRole("link", { name: t.sitemap.open }).getAttribute("href")).toBe(fixtures.ships.sitemap_url);
    expect(screen.getByRole("link", { name: t.robots.open }).getAttribute("href")).toBe(fixtures.ships.robots_url);
    const sitemap = screen.getByRole("table", { name: t.sitemap.caption });
    expect(within(sitemap).getAllByRole("row")).toHaveLength(fixtures.ships.sitemap.length + 1);
    expect(within(sitemap).getAllByText(t.sitemap.unknown).length).toBe(2);
    expect(screen.getByText(t.robots.next)).toBeTruthy();
    expect(screen.getByText(t.status(12, 12))).toBeTruthy();
  });

  it("reviews the codes before saving them, and sends both, an empty one as none", async () => {
    const onsave = vi.fn();
    render(SearchView, { view: { kind: "shown", answer: fixtures.ships }, onsave });
    const review = screen.getByRole("button", { name: t.verification.review });
    expect(review.hasAttribute("disabled")).toBe(true);
    await userEvent.type(screen.getByRole("textbox", { name: t.verification.google.label }), GOOGLE);
    await userEvent.click(review);
    const dialog = screen.getByRole("dialog", { name: t.confirm.title });
    expect(within(dialog).getByText(t.confirm.line(t.verification.google.label, t.confirm.none, GOOGLE))).toBeTruthy();
    await userEvent.click(within(dialog).getByRole("button", { name: t.confirm.confirm }));
    expect(onsave).toHaveBeenCalledWith({ google: GOOGLE, bing: null });
  });

  it("shows each page's structured data: what passed, what is missing, what is unreadable", () => {
    render(SearchView, { view: { kind: "shown", answer: fixtures.attention } });
    const checks = screen.getByRole("table", { name: t.checks.caption });
    expect(within(checks).getAllByText(t.checks.attention)).toHaveLength(1);
    expect(within(checks).getByText(t.checks.absent("Organization"))).toBeTruthy();
    expect(within(checks).getByText(t.checks.missing("SoftwareApplication", "offers"))).toBeTruthy();
    expect(within(checks).getByText("Block 3 is not JSON: expected value at line 1 column 2.")).toBeTruthy();
    expect(within(checks).getAllByText(t.checks.none)).toHaveLength(11);
    expect(screen.getByText(t.status(11, 12))).toBeTruthy();
  });

  it("lets someone without content:manage read the codes and change nothing", () => {
    render(SearchView, { view: { kind: "shown", answer: fixtures.readOnly } });
    expect(screen.getByText(t.viewOnly.title)).toBeTruthy();
    const google = screen.getByRole<HTMLInputElement>("textbox", { name: t.verification.google.label });
    expect(google.value).toBe(GOOGLE);
    expect(google.disabled).toBe(true);
    expect(screen.queryByRole("button", { name: t.verification.review })).toBeNull();
  });

  it("says a refused code in its words", () => {
    render(SearchView, { view: { kind: "shown", answer: fixtures.ships, error: fixtures.invalid } });
    expect(screen.getByText(t.refusals["invalid_code"]?.title ?? "")).toBeTruthy();
    expect(screen.getByText(fixtures.invalid.message)).toBeTruthy();
  });

  it("has words for every refusal its endpoints declare", () => {
    for (const endpoint of [siteSearchGet, siteVerificationSet]) {
      for (const code of endpoint.refusals) expect(t.refusals[code], `${endpoint.name}: ${code}`).toBeDefined();
    }
  });
});

describe("Site › Search's rules", () => {
  it("sends empty codes as none and finds only what changed", () => {
    expect(sentOf({ google: "  ", bing: " abc " })).toEqual({ google: null, bing: "abc" });
    expect(changesOf(fixtures.attention, { google: GOOGLE, bing: "0123456789ABCDEF0123456789ABCDEF" })).toEqual([]);
    expect(changesOf(fixtures.attention, { google: "", bing: "0123456789ABCDEF0123456789ABCDEF" })).toEqual([
      t.confirm.line(t.verification.google.label, GOOGLE, t.confirm.none),
    ]);
  });

  it("puts what is missing before what could be richer", () => {
    const landing = fixtures.attention.checks[0];
    if (!landing) throw new Error("the fixtures have no landing page");
    expect(checkLines(landing)).toEqual([
      t.checks.absent("Organization"),
      t.checks.missing("SoftwareApplication", "offers"),
      "Block 3 is not JSON: expected value at line 1 column 2.",
      t.checks.richer("SoftwareApplication", "aggregateRating or review"),
      t.checks.fine("WebSite"),
    ]);
  });
});
