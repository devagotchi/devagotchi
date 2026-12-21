import { render, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./Heartbeat.svelte?raw";
import Heartbeat from "./Heartbeat.svelte";
import { meta } from "./Heartbeat.variants.ts";

describe("Heartbeat", () => {
  it("says who holds it and when they were last heard from, in words", () => {
    const { container } = render(Heartbeat, { who: "claude", detail: "last heartbeat 12 s ago" });
    expect(container.textContent?.replace(/\s+/g, " ").trim()).toBe("claude last heartbeat 12 s ago");
    expect(container.querySelector("[data-state]")?.getAttribute("data-state")).toBe("live");
  });

  it("hides the mark from screen readers, so the words carry the state", () => {
    const { container } = render(Heartbeat, { who: "codex", state: "lapsed", detail: "stopped answering" });
    expect(container.querySelector(".mark")?.getAttribute("aria-hidden")).toBe("true");
    expect(container.querySelector("[data-state]")?.getAttribute("data-state")).toBe("lapsed");
  });

  it("carries the exact moment as a time when it is given", () => {
    render(Heartbeat, { who: "claude", detail: "4 s ago", datetime: "2026-12-20T10:00:00.000Z" });
    const time = screen.getByText("4 s ago");
    expect(time.tagName).toBe("TIME");
    expect(time.getAttribute("datetime")).toBe("2026-12-20T10:00:00.000Z");
  });

  it("shows only the name without a detail", () => {
    const { container } = render(Heartbeat, { who: "sam", state: "silent" });
    expect(container.querySelector(".detail")).toBeNull();
    expect(screen.getByText("sam")).toBeTruthy();
  });

  it("styles every variant it declares", () => expectVariantsStyled(meta, source));
});
