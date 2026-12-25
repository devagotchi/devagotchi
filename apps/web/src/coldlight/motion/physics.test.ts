import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

// Motion's gestures, caught so a test can play a hover and a press, and its animate, watched.
type End = () => void;
type Start = () => End | void;
const gestures = vi.hoisted(() => ({ hover: [] as Start[], press: [] as Start[], animate: vi.fn() }));
vi.mock("motion", () => ({
  animate: gestures.animate,
  hover: (_element: Element, start: Start) => {
    gestures.hover.push(start);
    return () => {};
  },
  press: (_element: Element, start: Start) => {
    gestures.press.push(start);
    return () => {};
  },
}));

const { feels, physics, sheen } = await import("./physics.ts");
const { springs } = await import("../tokens/build/springs.ts");

function reduce(motion: boolean) {
  window.matchMedia = ((query: string) => ({ matches: motion && query.includes("reduce") })) as typeof window.matchMedia;
}

function button(): HTMLButtonElement {
  const element = document.createElement("button");
  document.body.append(element);
  return element;
}

/** Where the last animate call sent the element, and with which spring. */
function last() {
  const call = gestures.animate.mock.calls.at(-1);
  return { to: call?.[1], spring: call?.[2] };
}

beforeEach(() => {
  gestures.hover.length = 0;
  gestures.press.length = 0;
  gestures.animate.mockClear();
  reduce(false);
});

afterEach(() => {
  document.body.replaceChildren();
});

describe("physics", () => {
  it("rises under a pointer, sinks and gives when pressed, and springs back up while still under it", () => {
    const { lift, sink, squash } = feels.control;
    physics("control")(button());
    const leave = gestures.hover[0]!();
    expect(last()).toEqual({ to: { y: -lift, scale: 1 }, spring: springs.lift });
    const letGo = gestures.press[0]!();
    expect(last()).toEqual({ to: { y: sink, scale: squash }, spring: springs.press });
    (letGo as End)();
    expect(last()).toEqual({ to: { y: -lift, scale: 1 }, spring: springs.release });
    (leave as End)();
    expect(last()).toEqual({ to: { y: 0, scale: 1 }, spring: springs.release });
  });

  it("does not move a disabled or busy control", () => {
    const disabled = button();
    disabled.disabled = true;
    physics()(disabled);
    const busy = button();
    busy.setAttribute("aria-busy", "true");
    physics()(busy);
    for (const start of [...gestures.hover, ...gestures.press]) expect(start()).toBeUndefined();
    expect(gestures.animate).not.toHaveBeenCalled();
  });

  it("attaches nothing when the person asked for less motion", () => {
    reduce(true);
    expect(physics("surface")(button())).toBeUndefined();
    expect(gestures.hover).toHaveLength(0);
    expect(gestures.press).toHaveLength(0);
  });
});

describe("sheen", () => {
  const at = (element: HTMLElement) => {
    element.getBoundingClientRect = () => ({ left: 100, top: 50, width: 200, height: 40 }) as DOMRect;
    return element;
  };
  const point = (x: number, y: number, pointerType = "mouse") =>
    Object.assign(new MouseEvent("pointermove", { clientX: x, clientY: y }), { pointerType });

  it("follows a mouse across the surface and goes when it leaves", () => {
    const element = at(button());
    const stop = sheen()(element);
    element.dispatchEvent(point(150, 60));
    expect(element.style.getPropertyValue("--sheen-x")).toBe("25%");
    expect(element.style.getPropertyValue("--sheen-y")).toBe("25%");
    expect(element.style.getPropertyValue("--sheen")).toBe("var(--sheen-color, var(--cl-color-effect-sheen))");
    element.dispatchEvent(new MouseEvent("pointerleave"));
    expect(element.style.getPropertyValue("--sheen")).toBe("");
    (stop as () => void)();
  });

  it("does not light a spot under a finger, and attaches nothing under reduced motion", () => {
    const element = at(button());
    sheen()(element);
    element.dispatchEvent(point(150, 60, "touch"));
    expect(element.style.getPropertyValue("--sheen")).toBe("");
    reduce(true);
    const still = at(button());
    expect(sheen()(still)).toBeUndefined();
    still.dispatchEvent(point(150, 60));
    expect(still.style.getPropertyValue("--sheen")).toBe("");
  });
});
