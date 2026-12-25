import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// Motion's hover, caught so a test can play it, and its animate, watched.
type Start = () => (() => void) | void;
const motion = vi.hoisted(() => ({ hover: [] as Start[], animate: vi.fn() }));
vi.mock("motion", () => ({
  animate: motion.animate,
  hover: (_element: Element, start: Start) => {
    motion.hover.push(start);
    return () => {};
  },
}));

const { interaction, interactions, waveCircle } = await import("./interaction.ts");
const { FOLLOW } = await import("./springs.ts");
const { springs } = await import("../tokens/build/springs.ts");

function reduce(less: boolean) {
  window.matchMedia = ((query: string) => ({ matches: less && query.includes("reduce") })) as typeof window.matchMedia;
}

/** A control with its layers, as Button lays them out, 200 by 40 at (100, 50). */
function control(): { button: HTMLButtonElement; surface: HTMLElement; content: HTMLElement; wave: HTMLElement } {
  const button = document.createElement("button");
  button.innerHTML = '<span data-layer="surface"><span data-layer="wave"></span></span><span data-layer="content">Save</span>';
  document.body.append(button);
  const surface = button.querySelector<HTMLElement>('[data-layer="surface"]')!;
  surface.getBoundingClientRect = () => ({ left: 100, top: 50, right: 300, bottom: 90, width: 200, height: 40 }) as DOMRect;
  return {
    button,
    surface,
    content: button.querySelector<HTMLElement>('[data-layer="content"]')!,
    wave: button.querySelector<HTMLElement>('[data-layer="wave"]')!,
  };
}

/** Each animate call's element and target, in order. */
const calls = () => motion.animate.mock.calls.map(([element, to, options]) => ({ element, to, options }));

beforeEach(() => {
  motion.hover.length = 0;
  motion.animate.mockClear();
  reduce(false);
});

afterEach(() => document.body.replaceChildren());

describe("the wave", () => {
  it("is centred on the press and just reaches the farthest corner", () => {
    const circle = waveCircle({ width: 200, height: 40 }, { x: 50, y: 10 });
    const radius = Math.hypot(150, 30);
    expect(circle).toEqual({ left: 50 - radius, top: 10 - radius, size: radius * 2 });
  });
});

describe("interaction", () => {
  it("sinks the surface and gives, the words down less and unscaled at once, and spreads the wave from the pointer", () => {
    const { button, surface, content, wave } = control();
    interaction("commit")(button);
    button.dispatchEvent(new PointerEvent("pointerdown", { button: 0, clientX: 150, clientY: 60 }));
    const { sink, squash, words } = interactions.commit;
    expect(calls()).toEqual([
      { element: surface, to: { y: sink, scale: squash }, options: springs.press },
      { element: content, to: { y: sink - words.hold }, options: springs.press },
      { element: wave, to: { scale: [0, 1], opacity: [1, 0.5] }, options: springs.settle },
    ]);
    const radius = waveCircle({ width: 200, height: 40 }, { x: 50, y: 10 }).size;
    expect(Number.parseFloat(wave.style.width)).toBeCloseTo(radius, 2);
    expect(Number.parseFloat(wave.style.left)).toBeCloseTo(50 - radius / 2, 2);
  });

  it("springs back on its own spring when let go, and the wave fades", () => {
    const { button, surface, wave } = control();
    interaction("toggle")(button);
    button.dispatchEvent(new PointerEvent("pointerdown", { button: 0, clientX: 150, clientY: 60 }));
    motion.animate.mockClear();
    button.dispatchEvent(new PointerEvent("pointerup"));
    expect(calls()[0]).toEqual({ element: surface, to: { y: 0, scale: 1 }, options: interactions.toggle.release });
    expect(calls().at(-1)).toEqual({ element: wave, to: { opacity: 0 }, options: springs.settle });
  });

  it("answers Enter and Space from the keyboard, the wave from the middle, and a held key only once", () => {
    const { button, wave } = control();
    interaction("tap")(button);
    for (const key of ["Enter", " "]) {
      motion.animate.mockClear();
      button.dispatchEvent(new KeyboardEvent("keydown", { key }));
      button.dispatchEvent(new KeyboardEvent("keydown", { key, repeat: true }));
      expect(calls().filter((call) => call.element === wave)).toHaveLength(1);
      // From the middle: the circle's centre is the surface's.
      const size = Number.parseFloat(wave.style.width);
      expect(Number.parseFloat(wave.style.left) + size / 2).toBeCloseTo(100);
      button.dispatchEvent(new KeyboardEvent("keyup", { key }));
    }
  });

  it("rises under a pointer and comes back to rest from there, but the go and caution kinds never rise", () => {
    const { button, surface } = control();
    interaction("tap")(button);
    const leave = motion.hover[0]!() as () => void;
    expect(calls()[0]).toEqual({ element: surface, to: { y: -interactions.tap.lift, scale: 1 }, options: springs.lift });
    leave();
    expect(calls().at(-2)).toEqual({ element: surface, to: { y: 0, scale: 1 }, options: springs.release });
    expect(interactions.go.lift).toBe(0);
    expect(interactions.caution.lift).toBe(0);
  });

  it("does not move a disabled or busy control, and a go spreads no wave", () => {
    const { button, wave } = control();
    button.disabled = true;
    interaction("tap")(button);
    button.dispatchEvent(new KeyboardEvent("keydown", { key: "Enter" }));
    expect(motion.hover[0]!()).toBeUndefined();
    expect(motion.animate).not.toHaveBeenCalled();
    const go = control();
    interaction("go")(go.button);
    go.button.dispatchEvent(new PointerEvent("pointerdown", { button: 0, clientX: 150, clientY: 60 }));
    expect(calls().some((call) => call.element === go.wave)).toBe(false);
    expect(calls().some((call) => call.element === wave)).toBe(false);
  });

  it("attaches nothing when the person asked for less motion", () => {
    reduce(true);
    const { button } = control();
    expect(interaction("commit")(button)).toBeUndefined();
    button.dispatchEvent(new PointerEvent("pointerdown", { button: 0 }));
    expect(motion.animate).not.toHaveBeenCalled();
  });

  it("floats the words above the rising surface on their own spring, a beat later, and settles them after it", () => {
    const { button, surface, content } = control();
    interaction("tap")(button);
    const leave = motion.hover[0]!();
    const { lift, words } = interactions.tap;
    expect(calls()).toEqual([
      { element: surface, to: { y: -lift, scale: 1 }, options: springs.lift },
      { element: content, to: { y: -lift - words.float }, options: { ...words.spring, delay: FOLLOW } },
    ]);
    expect(Number.isInteger(-lift - words.float)).toBe(true);
    motion.animate.mockClear();
    leave?.();
    expect(calls()).toEqual([
      { element: surface, to: { y: 0, scale: 1 }, options: springs.release },
      { element: content, to: { y: 0 }, options: { ...words.spring, delay: FOLLOW } },
    ]);
  });

  it("keeps the words still where the kind does not rise: going somewhere, and caution", () => {
    for (const name of ["go", "caution"] as const) {
      expect(interactions[name].words.float, name).toBe(0);
      expect(interactions[name].words.hold, name).toBe(0);
    }
    for (const kind of Object.values(interactions)) expect(kind.words.hold).toBeLessThanOrEqual(kind.sink);
  });
});
