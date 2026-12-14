// What a browser has and jsdom does not, for every test (vite.config.ts `setupFiles`): a
// `matchMedia` that reports reduced motion and nothing else (Svelte's `svelte/motion` asks as
// it loads; tests then see every value at once, not a frame of its animation), and a
// `ResizeObserver` that never reports (SvelteFlow measures its nodes).
if (typeof window !== "undefined" && typeof window.matchMedia !== "function") {
  window.matchMedia = (query: string) =>
    ({
      matches: query.includes("prefers-reduced-motion: reduce"),
      media: query,
      onchange: null,
      addEventListener() {},
      removeEventListener() {},
      addListener() {},
      removeListener() {},
      dispatchEvent: () => false,
    }) as MediaQueryList;
}

if (typeof globalThis.ResizeObserver === "undefined") {
  globalThis.ResizeObserver = class {
    observe() {}
    unobserve() {}
    disconnect() {}
  } as unknown as typeof ResizeObserver;
}
