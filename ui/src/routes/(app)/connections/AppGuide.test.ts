import { render, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import AppGuide from "./AppGuide.svelte";
import { content } from "./content.ts";
import { list } from "./fixtures.ts";

describe("AppGuide", () => {
  it("names where the app makes its key and calls the hub", () => {
    render(AppGuide, { callUrl: list.call_url, keysUrl: list.keys_url });
    expect(screen.getByRole("heading", { level: 2 }).textContent).toBe(content.guide.title);
    expect(screen.getByRole("link", { name: content.guide.keys }).getAttribute("href")).toBe(list.keys_url);
    expect(screen.getAllByRole("listitem")).toHaveLength(content.guide.steps.length);
  });

  it("shows a server function and an Edge Function that call this hub with the app's secret", () => {
    const { container } = render(AppGuide, { callUrl: list.call_url, keysUrl: list.keys_url });
    const snippets = [...container.querySelectorAll("pre code")].map((code) => code.textContent ?? "");
    expect(snippets).toEqual([content.guide.serverFunctionCode(list.call_url), content.guide.edgeFunctionCode(list.call_url)]);
    for (const snippet of snippets) {
      expect(snippet).toContain(list.call_url);
      expect(snippet).toContain("DEVAGOTCHI_API_KEY");
      expect(snippet).toContain('connection: "resend"');
      // A placeholder for the key, never one: no Devagotchi key and no Resend key is written.
      expect(snippet).not.toMatch(/dgk_[A-Za-z0-9]/);
      expect(snippet).not.toMatch(/re_[A-Za-z0-9]/);
    }
  });
});
