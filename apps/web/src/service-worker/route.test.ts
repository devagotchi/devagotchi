import { describe, expect, it } from "vitest";
import { build, HUB_FRAME, HUB_OFFLINE, keepable, route } from "./route.ts";

const origin = "https://app.example.test";
const built = build(
  [{ path: "_app/immutable/entry/start.abc.js" }, { path: "/_app/version.json" }],
  [{ path: "favicon.svg" }],
  [{ path: "/" }, { path: "/home" }, { path: "/oauth/authorize" }, { path: "/cloud/settings/providers/" }, { path: "/llms.txt" }],
  `${origin}/sw.js`,
);
const at = (path: string, method = "GET", navigate = false, from = origin) =>
  route(method, navigate, new URL(path, from), origin, built);

describe("the worker's routes", () => {
  it("reads the build's lists as paths from the site's root, pages without the hub's landing or files", () => {
    expect([...built.files]).toEqual(["/_app/immutable/entry/start.abc.js", "/_app/version.json", "/favicon.svg"]);
    expect([...built.pages]).toEqual(["/home", "/oauth/authorize", "/cloud/settings/providers"]);
  });

  it("answers the build's files and pages from this version's copy", () => {
    expect(at("/_app/immutable/entry/start.abc.js")).toEqual({ kind: "build", key: "/_app/immutable/entry/start.abc.js" });
    expect(at("/home", "GET", true)).toEqual({ kind: "page", key: "/home" });
    expect(at("/home?channel=dev", "GET", true)).toEqual({ kind: "page", key: "/home" });
    expect(at("/cloud/settings/providers/", "GET", true)).toEqual({ kind: "page", key: "/cloud/settings/providers" });
  });

  it("keeps the hub's own phone pages working offline until they convert", () => {
    for (const page of ["/app", "/app/boards/p1", "/approvals"]) {
      expect(at(page, "GET", true)).toEqual({ kind: "hub-page" });
    }
    for (const file of HUB_FRAME) expect(at(file)).toEqual({ kind: "hub-frame", key: file });
    expect(HUB_OFFLINE).toBe("/app/offline");
  });

  it("never answers an account's data, a write, sign-in or another site", () => {
    for (const path of ["/api/v1/machines", "/mcp", "/auth/login", "/sw.js", "/"]) {
      expect(at(path, "GET", path !== "/api/v1/machines" && path !== "/mcp")).toEqual({ kind: "hub" });
    }
    expect(at("/home", "POST", true)).toEqual({ kind: "hub" });
    expect(at("/_app/immutable/entry/start.abc.js", "GET", false, "https://cdn.example.test")).toEqual({ kind: "hub" });
    // A page of the build is a page only when it is navigated to; fetched, it is the hub's.
    expect(at("/home")).toEqual({ kind: "hub" });
    // The approval screen is a page of the build, and the hub answers it `no-store` for each
    // request (`keepable` below), so it is never kept and always the hub's.
    expect(at("/oauth/authorize?client_id=x", "GET", true)).toEqual({ kind: "page", key: "/oauth/authorize" });
  });

  it("keeps a page only when the hub lets it: never one answered for one request, a redirect or a refusal", () => {
    const answer = (status: number, cache: string | null, redirected = false) => ({
      ok: status >= 200 && status < 300,
      redirected,
      headers: { get: (name: string) => (name === "cache-control" ? cache : null) },
    });
    expect(keepable(answer(200, "no-cache"))).toBe(true);
    expect(keepable(answer(200, null))).toBe(true);
    expect(keepable(answer(200, "no-store"))).toBe(false);
    expect(keepable(answer(200, "private, No-Store"))).toBe(false);
    expect(keepable(answer(200, "no-cache", true))).toBe(false);
    expect(keepable(answer(400, "no-cache"))).toBe(false);
  });
});
