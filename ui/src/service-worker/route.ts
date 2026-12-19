// Which way the worker answers a request (mobile-experience O1). Pure, so the rules are tested
// without a browser (`route.test.ts`).
//
// The worker keeps only what is the same for everyone: this build's files and pages, and the
// frame of the hub's own phone pages. It never keeps an account's data: `/api/`, `/mcp`,
// sign-in and everything else go straight to the hub. The data a page shows offline is the
// page's own cache (O2), kept per account and cleared at sign-out.

/** How the worker answers one request. */
export type Answer =
  /** A file of this build, named by its content or shipped with it: kept, answered from the copy. */
  | { kind: "build"; key: string }
  /** A page of this build: answered from this version's copy, so it opens at once and offline. */
  | { kind: "page"; key: string }
  /** One of the hub's own phone pages (until they convert): the hub, else its offline page. */
  | { kind: "hub-page" }
  /** The script or stylesheet of the hub's own phone pages: the hub, else the kept copy. */
  | { kind: "hub-frame"; key: string }
  /** Anything else: the worker stays out of it. */
  | { kind: "hub" };

/** What this build is, as paths from the site's root. */
export interface Build {
  /** The files SvelteKit wrote and the static files shipped with them. */
  files: ReadonlySet<string>;
  /** The build's pages (prerendered shells; their data comes from `/api/`), kept when `keepable`. */
  pages: ReadonlySet<string>;
}

/** The hub's own phone pages' offline page. */
export const HUB_OFFLINE = "/app/offline";
/** The script and stylesheet those pages need to show it. */
export const HUB_FRAME: readonly string[] = ["/assets/hub.css", "/assets/reveal.js", "/assets/app.js"];
/** The installed app's manifest: where the worker reads the hub's name and icon. */
export const MANIFEST = "/manifest.webmanifest";

/** `path` without a trailing slash (but `/` stays). */
export function trimmed(path: string): string {
  return path.length > 1 && path.endsWith("/") ? path.slice(0, -1) : path;
}

/** The build's lists (SvelteKit's `$app/manifest`) as paths from the site's root. */
export function build(
  immutable: ReadonlyArray<{ path: string }>,
  assets: ReadonlyArray<{ path: string }>,
  prerendered: ReadonlyArray<{ path: string }>,
  base: string,
): Build {
  const at = (path: string) => trimmed(new URL(path, base).pathname);
  return {
    files: new Set([...immutable, ...assets].map((file) => at(file.path))),
    // The hub answers `/` with its own landing page, not the build's.
    pages: new Set(prerendered.map((page) => at(page.path)).filter((path) => path !== "/" && !path.includes("."))),
  };
}

function hubPage(path: string): boolean {
  return path === "/app" || path.startsWith("/app/") || path === "/approvals";
}

/**
 * Whether the hub's answer for a page of the build may be kept: a good answer, not a redirect,
 * and not `no-store`. The hub marks a page `no-store` when a route of its own answered it for
 * that request alone (the approval screen, after checking who asks), so the worker never shows a
 * kept copy in place of the hub's checks.
 */
export function keepable(answer: { ok: boolean; redirected: boolean; headers: { get(name: string): string | null } }): boolean {
  const cache = answer.headers.get("cache-control") ?? "";
  return answer.ok && !answer.redirected && !/(^|,)\s*no-store\s*(,|$)/i.test(cache);
}

/** How to answer `method` `url` (a navigation when `navigate`), on a hub at `origin`. */
export function route(method: string, navigate: boolean, url: URL, origin: string, built: Build): Answer {
  if (method !== "GET" || url.origin !== origin) return { kind: "hub" };
  const path = trimmed(url.pathname);
  if (built.files.has(path)) return { kind: "build", key: path };
  if (navigate) {
    if (built.pages.has(path)) return { kind: "page", key: path };
    if (hubPage(path)) return { kind: "hub-page" };
    return { kind: "hub" };
  }
  if (HUB_FRAME.includes(path)) return { kind: "hub-frame", key: path };
  return { kind: "hub" };
}
