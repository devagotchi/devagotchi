import { render, screen, within } from "@testing-library/svelte";
import { createRawSnippet } from "svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./PageShell.svelte?raw";
import PageShell from "./PageShell.svelte";
import { meta, type PageNav } from "./PageShell.variants.ts";

const words = (text: string) => createRawSnippet(() => ({ render: () => `<p>${text}</p>` }));
const children = words("The page");

const nav: PageNav = {
  section: "Settings",
  label: "Settings pages",
  tabs: [
    { id: "service", label: "Service", href: "/settings/service" },
    { id: "dns", label: "Domain", href: "/settings/dns", current: true },
  ],
};

describe("PageShell", () => {
  it("names the page with its only h1, its section and its summary grouped with it", () => {
    render(PageShell, { title: "Domain", summary: "Where each address points.", nav, children });
    const headings = screen.getAllByRole("heading", { level: 1 });
    expect(headings.map((heading) => heading.textContent)).toEqual(["Domain"]);
    const group = headings[0]?.closest("hgroup");
    expect(group?.textContent).toContain("Settings");
    expect(group?.textContent).toContain("Where each address points.");
    expect(screen.getByText("The page")).toBeTruthy();
  });

  it("shows the section's pages as link tabs, the page shown current", () => {
    render(PageShell, { title: "Domain", nav, children });
    const tabs = screen.getByRole("navigation", { name: "Settings pages" });
    expect(within(tabs).getByRole("link", { name: "Domain" }).getAttribute("aria-current")).toBe("page");
    expect(within(tabs).getByRole("link", { name: "Service" }).getAttribute("href")).toBe("/settings/service");
  });

  it("shows no row of tabs for a section of one page, nor the section's name twice", () => {
    const one: PageNav = { section: "Activity", label: "Activity pages", tabs: [{ id: "all", label: "Activity", href: "/activity", current: true }] };
    render(PageShell, { title: "Activity", nav: one, children });
    expect(screen.queryByRole("navigation")).toBeNull();
    expect(screen.getAllByText("Activity")).toHaveLength(1);
  });

  it("puts the status and the main action beside the name, and folds how it works away", () => {
    render(PageShell, {
      title: "Domain",
      children,
      status: words("All 7 right"),
      action: createRawSnippet(() => ({ render: () => "<button>Check again</button>" })),
      helpLabel: "How this works",
      help: words("Each address needs one record."),
    });
    const header = screen.getByRole("banner");
    expect(within(header).getByText("All 7 right")).toBeTruthy();
    expect(within(header).getByRole("button", { name: "Check again" })).toBeTruthy();
    const details = screen.getByText("How this works").closest("details");
    expect(details?.open).toBe(false);
    expect(details?.textContent).toContain("Each address needs one record.");
  });

  it("styles every variant it declares, and no other", () => {
    expectVariantsStyled(meta, source);
  });
});
