import { render, screen, within } from "@testing-library/svelte";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { expectVariantsStyled } from "../../testing/variants.ts";
import source from "./RouteMap.svelte?raw";
import RouteMap from "./RouteMap.svelte";
import RoutePanel from "./RoutePanel.svelte";
import { meta, type RouteMapWords } from "./RouteMap.variants.ts";
import { canRoute, ends, initial, routeId, type Reacher, type Route, type Service } from "./routes.ts";

const reachers: Reacher[] = [
  { id: "claude", title: "Claude", detail: "AI app", kind: "ai" },
  { id: "shop", title: "Lovable shop", detail: "App", kind: "app" },
];
const services: Service[] = [
  { id: "resend", title: "Resend", detail: "Email" },
  { id: "stripe", title: "Stripe", detail: "Payments" },
];
const routes: Route[] = [{ from: "claude", to: "resend", live: true }];
const words: RouteMapWords = {
  reaches: "Can reach",
  reachedBy: "Reached by",
  close: "Close",
  nothing: "Nothing to route to yet",
  routes: (count, side) => (side === "reacher" ? `Reaches ${count} services` : `Reached by ${count}`),
};

function map() {
  return render(RouteMap, {
    label: "Routes",
    summary: "1 app reaches 1 service",
    reachers,
    services,
    routes,
    words,
    onroute: () => {},
    onunroute: () => {},
  });
}

describe("routes", () => {
  it("joins a reacher to a service once, and nothing else", () => {
    expect(canRoute(routes, reachers, services, "shop", "resend")).toBe(true);
    expect(canRoute(routes, reachers, services, "claude", "resend")).toBe(false);
    expect(canRoute(routes, reachers, services, "resend", "claude")).toBe(false);
    expect(canRoute(routes, reachers, services, "claude", "shop")).toBe(false);
    expect(canRoute(routes, reachers, services, "nobody", "stripe")).toBe(false);
  });

  it("finds each end's other ends, names a route, and draws a name by its initial", () => {
    expect([...ends(routes, "claude")]).toEqual(["resend"]);
    expect([...ends(routes, "resend")]).toEqual(["claude"]);
    expect(routeId({ from: "claude", to: "resend" })).toBe("claude->resend");
    expect(initial("Lovable shop")).toBe("L");
    expect(initial("  42 things")).toBe("4");
    expect(initial("—")).toBe("?");
  });
});

describe("RouteMap", () => {
  // SvelteFlow draws nothing in jsdom (the map has no size there): the map's ends and lines are
  // checked in Storybook; here, what a screen reader gets without them.
  it("is a figure named by its label, with the map in words", () => {
    map();
    expect(screen.getByRole("figure", { name: "Routes" })).toBeTruthy();
    expect(screen.getByText("1 app reaches 1 service")).toBeTruthy();
  });

  it("styles every variant it declares", () => expectVariantsStyled(meta, source));
});

describe("RoutePanel", () => {
  const panel = (extra: Partial<{ ontoggle: (id: string, on: boolean) => void; onclose: () => void; others: Array<{ id: string; title: string }> }> = {}) =>
    render(RoutePanel, {
      title: "Claude",
      detail: "AI app",
      legend: "Can reach",
      others: services,
      joined: ends(routes, "claude"),
      nothing: "Nothing to route to yet",
      close: "Close",
      ontoggle: () => {},
      onclose: () => {},
      ...extra,
    });

  it("is a region named after its end, with every route it could have as a checkbox", () => {
    panel();
    const region = screen.getByRole("region", { name: "Claude" });
    expect(within(region).getByRole("group", { name: "Can reach" })).toBeTruthy();
    const resend = within(region).getByRole("checkbox", { name: "Resend" }) as HTMLInputElement;
    const stripe = within(region).getByRole("checkbox", { name: "Stripe" }) as HTMLInputElement;
    expect([resend.checked, stripe.checked]).toEqual([true, false]);
  });

  it("asks for a route when a box is ticked, takes it away when cleared, and closes", async () => {
    const ontoggle = vi.fn();
    const onclose = vi.fn();
    panel({ ontoggle, onclose });
    await userEvent.click(screen.getByRole("checkbox", { name: "Stripe" }));
    expect(ontoggle).toHaveBeenLastCalledWith("stripe", true);
    await userEvent.click(screen.getByRole("checkbox", { name: "Resend" }));
    expect(ontoggle).toHaveBeenLastCalledWith("resend", false);
    await userEvent.click(screen.getByRole("button", { name: "Close" }));
    expect(onclose).toHaveBeenCalledOnce();
  });

  it("says so when there is nothing to route to", () => {
    panel({ others: [] });
    expect(screen.getByText("Nothing to route to yet")).toBeTruthy();
    expect(screen.queryByRole("checkbox")).toBeNull();
  });
});
