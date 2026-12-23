import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// Motion's animate, watched: each slide finishes at once when it is awaited.
const motion = vi.hoisted(() => ({
  animate: vi.fn(() => ({ stop: vi.fn(), then: (done: () => void) => Promise.resolve(done()) })),
}));
vi.mock("motion", () => ({ animate: motion.animate }));

const { axisOf, clearOfEdges, dismisses, follow, gesture, ownsTouch, slideIn, swipeBetween, swipeOf, swipesUp, swipeUp } = await import("./gestures.ts");
const { springs } = await import("../tokens/build/springs.ts");

// A phone's width, so the thresholds read as they do on one.
const WIDTH = 390;

describe("the gesture decisions", () => {
  it("leaves the screen's edges to the phone: no swipe starts within the edge of either side", () => {
    expect(clearOfEdges(gesture.edge - 10, WIDTH)).toBe(false);
    expect(clearOfEdges(gesture.edge, WIDTH)).toBe(false);
    expect(clearOfEdges(WIDTH - gesture.edge, WIDTH)).toBe(false);
    expect(clearOfEdges(WIDTH - 5, WIDTH)).toBe(false);
    expect(clearOfEdges(gesture.edge + 1, WIDTH)).toBe(true);
    expect(clearOfEdges(WIDTH / 2, WIDTH)).toBe(true);
  });

  it("decides a move's direction only once it has gone far enough, and sideways only when mostly so", () => {
    expect(axisOf(4, 4)).toBeUndefined();
    expect(axisOf(gesture.slop, 0)).toBeUndefined();
    expect(axisOf(30, 5)).toBe("x");
    expect(axisOf(-30, 10)).toBe("x");
    expect(axisOf(30, 25)).toBe("y");
    expect(axisOf(5, -30)).toBe("y");
  });

  it("goes to the next place on a swipe left and the previous on a swipe right, past a share of the width", () => {
    const far = WIDTH * gesture.share + 10;
    expect(swipeOf({ dx: -far, dy: 8, ms: 600 }, WIDTH)).toBe("next");
    expect(swipeOf({ dx: far, dy: -8, ms: 600 }, WIDTH)).toBe("prev");
  });

  it("goes nowhere on a slow swipe short of the threshold", () => {
    const short = WIDTH * gesture.share - 10;
    expect(swipeOf({ dx: -short, dy: 0, ms: 1000 }, WIDTH)).toBeUndefined();
  });

  it("takes a quick flick past its distance, but not a twitch", () => {
    const flick = gesture.flick.distance + 12;
    expect(swipeOf({ dx: -flick, dy: 0, ms: 50 }, WIDTH)).toBe("next");
    expect(swipeOf({ dx: -(gesture.flick.distance - 8), dy: 0, ms: 10 }, WIDTH)).toBeUndefined();
  });

  it("ignores a move that goes up or down more than sideways, however far", () => {
    expect(swipeOf({ dx: 200, dy: 300, ms: 300 }, WIDTH)).toBeUndefined();
    expect(swipeOf({ dx: -200, dy: 160, ms: 300 }, WIDTH)).toBeUndefined();
  });

  it("opens the Go-to sheet on a swipe up from the tab bar, not on a short or slanting one", () => {
    expect(swipesUp(0, -(gesture.up.distance + 10))).toBe(true);
    expect(swipesUp(0, -(gesture.up.distance - 10))).toBe(false);
    expect(swipesUp(gesture.up.drift + 10, -80)).toBe(false);
    expect(swipesUp(0, 80)).toBe(false);
  });

  it("closes a sheet dragged down far enough, or flicked down, and keeps one barely moved", () => {
    expect(dismisses(gesture.drag.distance + 1, 2000)).toBe(true);
    expect(dismisses(gesture.drag.flick + 16, 40)).toBe(true);
    expect(dismisses(gesture.drag.flick + 16, 2000)).toBe(false);
    expect(dismisses(gesture.drag.flick - 4, 1)).toBe(false);
  });

  it("lets a page follow the finger less toward an end, where there is no place", () => {
    expect(follow(100, true)).toBe(100 * gesture.follow.toward);
    expect(follow(-100, false)).toBe(-100 * gesture.follow.end);
  });
});

describe("what keeps a touch for itself", () => {
  afterEach(() => document.body.replaceChildren());

  function area(html: string): HTMLElement {
    const element = document.createElement("div");
    element.innerHTML = html;
    document.body.append(element);
    return element;
  }

  it("is a field, a table, code or anything marked data-no-swipe, up to the page", () => {
    const page = area(`<form><input id="field" /></form><div data-no-swipe><span id="chart">a</span></div><table><tbody><tr><td id="cell">1</td></tr></tbody></table><p id="words">Words</p>`);
    expect(ownsTouch(page.querySelector("#field"), page)).toBe(true);
    expect(ownsTouch(page.querySelector("#chart"), page)).toBe(true);
    expect(ownsTouch(page.querySelector("#cell"), page)).toBe(true);
    expect(ownsTouch(page.querySelector("#words"), page)).toBe(false);
    expect(ownsTouch(page, page)).toBe(false);
  });

  it("is anything that scrolls sideways, and not something merely wide", () => {
    const page = area(`<div id="scroller" style="overflow-x: auto"><span id="inside">x</span></div><div id="wide" style="overflow-x: visible"><span id="clipped">x</span></div>`);
    for (const id of ["scroller", "wide"]) {
      const element = page.querySelector(`#${id}`) as HTMLElement;
      Object.defineProperty(element, "scrollWidth", { value: 800 });
      Object.defineProperty(element, "clientWidth", { value: 300 });
    }
    expect(ownsTouch(page.querySelector("#inside"), page)).toBe(true);
    expect(ownsTouch(page.querySelector("#clipped"), page)).toBe(false);
  });
});

/** A touch event at `x`, `y` (jsdom has no Touch), its time set so a swipe has a speed. */
function touch(type: string, target: EventTarget, x: number, y: number, at: number) {
  const event = new Event(type, { bubbles: true, cancelable: true });
  const point = [{ clientX: x, clientY: y }];
  Object.defineProperty(event, type === "touchend" ? "changedTouches" : "touches", { value: point });
  if (type === "touchend") Object.defineProperty(event, "touches", { value: [] });
  Object.defineProperty(event, "timeStamp", { value: at });
  target.dispatchEvent(event);
}

/** A finger from (x0, y0) to (x1, y1) over `ms` milliseconds. */
function swipe(target: EventTarget, [x0, y0]: [number, number], [x1, y1]: [number, number], ms = 400) {
  touch("touchstart", target, x0, y0, 1000);
  touch("touchmove", target, (x0 + x1) / 2, (y0 + y1) / 2, 1000 + ms / 2);
  touch("touchmove", target, x1, y1, 1000 + ms);
  touch("touchend", target, x1, y1, 1000 + ms);
}

describe("swiping between places", () => {
  let width: number;
  beforeEach(() => {
    width = window.innerWidth;
    Object.defineProperty(window, "innerWidth", { value: WIDTH, configurable: true });
  });
  afterEach(() => {
    Object.defineProperty(window, "innerWidth", { value: width, configurable: true });
    document.body.replaceChildren();
  });

  function page() {
    const element = document.createElement("div");
    element.innerHTML = `<p id="words">Words</p><input id="field" />`;
    document.body.append(element);
    const go = vi.fn();
    const stop = swipeBetween(element, { has: () => true, go });
    return { element, go, stop, words: element.querySelector("#words")!, field: element.querySelector("#field")! };
  }

  it("goes to the next place on a swipe left across the page, and the previous on a swipe right", () => {
    const { go, words } = page();
    swipe(words, [300, 400], [100, 410]);
    swipe(words, [100, 400], [300, 395]);
    expect(go.mock.calls).toEqual([["next"], ["prev"]]);
  });

  it("ignores a swipe that starts at the screen's edge, in a field, or off the page", () => {
    const { go, words, field } = page();
    swipe(words, [gesture.edge - 4, 400], [250, 400]);
    swipe(words, [WIDTH - 4, 400], [100, 400]);
    swipe(field, [300, 400], [100, 400]);
    swipe(document.body, [300, 400], [100, 400]);
    expect(go).not.toHaveBeenCalled();
  });

  it("ignores scrolling up and down, and a short slow drag", () => {
    const { go, words } = page();
    swipe(words, [200, 600], [150, 200]);
    swipe(words, [200, 400], [170, 400], 2000);
    expect(go).not.toHaveBeenCalled();
  });

  it("goes nowhere where there is no place that way, and stops listening when told", () => {
    const element = document.createElement("div");
    document.body.append(element);
    const go = vi.fn();
    const stop = swipeBetween(element, { has: (way) => way === "prev", go });
    swipe(element, [300, 400], [80, 400]);
    expect(go).not.toHaveBeenCalled();
    expect(element.style.transform).toBe("");
    stop();
    swipe(element, [80, 400], [300, 400]);
    expect(go).not.toHaveBeenCalled();
  });
});

describe("a page reached by a swipe or a tab", () => {
  const matchMedia = window.matchMedia;
  afterEach(() => {
    window.matchMedia = matchMedia;
    motion.animate.mockClear();
    document.body.replaceChildren();
  });

  function page(width: number) {
    const element = document.createElement("main");
    element.getBoundingClientRect = () => ({ width }) as DOMRect;
    document.body.append(element);
    return element;
  }

  it("comes in from the side it was reached from, on the settle spring, and is left with no transform", async () => {
    window.matchMedia = ((query: string) => ({ ...matchMedia(query), matches: false })) as typeof window.matchMedia;
    const element = page(400);
    slideIn(element, "next");
    slideIn(element, "prev");
    await Promise.resolve();
    expect(motion.animate.mock.calls).toEqual([
      [element, { x: [400 * gesture.arrive, 0], opacity: [0.5, 1] }, springs.settle],
      [element, { x: [-400 * gesture.arrive, 0], opacity: [0.5, 1] }, springs.settle],
    ]);
    expect(element.style.transform).toBe("");
    expect(element.style.opacity).toBe("");
  });

  it("is simply there under reduced motion", () => {
    slideIn(page(400), "next");
    expect(motion.animate).not.toHaveBeenCalled();
  });
});

describe("swiping up on the tab bar", () => {
  afterEach(() => document.body.replaceChildren());

  it("opens on a swipe up, and not on a tap or a sideways move", () => {
    const bar = document.createElement("nav");
    document.body.append(bar);
    const open = vi.fn();
    const stop = swipeUp(open)(bar) as () => void;
    touch("touchstart", bar, 100, 800, 0);
    touch("touchend", bar, 100, 800, 80);
    touch("touchstart", bar, 100, 800, 0);
    touch("touchend", bar, 220, 790, 80);
    expect(open).not.toHaveBeenCalled();
    touch("touchstart", bar, 100, 800, 0);
    touch("touchend", bar, 104, 720, 120);
    expect(open).toHaveBeenCalledTimes(1);
    stop();
  });
});
