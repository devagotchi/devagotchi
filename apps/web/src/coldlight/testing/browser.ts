// What a browser has and jsdom does not, for every test (vite.config.ts `setupFiles`): a
// `matchMedia` that reports reduced motion and nothing else (Svelte's `svelte/motion` asks as
// it loads; tests then see every value at once, not a frame of its animation), a
// `ResizeObserver` that never reports (SvelteFlow measures its nodes), and an `animate` whose
// animation is over at once (Svelte's transitions run on it, as LayerChart's tooltip fades).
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

if (typeof Element !== "undefined" && typeof Element.prototype.animate !== "function") {
  Element.prototype.animate = function animate() {
    const animation = {
      currentTime: 0,
      playState: "finished",
      finished: Promise.resolve(),
      onfinish: null as null | (() => void),
      oncancel: null,
      cancel() {},
      finish() {},
      play() {},
      pause() {},
      reverse() {},
      addEventListener() {},
      removeEventListener() {},
    };
    queueMicrotask(() => animation.onfinish?.());
    return animation as unknown as Animation;
  };
}
