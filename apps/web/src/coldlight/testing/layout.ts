// The layout check every story gets in the story run (`npm run test-stories`, ADR 0018), at a
// phone's width and a computer's (story-matrix.ts): nothing reaches past the page's sides, so it never
// scrolls sideways (ui.md Q16), and no two visible words, fields or controls are drawn over each
// other in the same layer. Axe cannot see either: it reads the page's tree, not where its boxes
// land. `.storybook/preview.ts` runs `checkLayout` after each story's play function. The decisions
// (`overlap`, `collisions`, `describe`) are plain functions over boxes, tested in layout.test.ts;
// the rest reads the boxes from the browser.

/** A rectangle in CSS pixels, as `getBoundingClientRect` gives it. */
export interface Box {
  left: number;
  top: number;
  right: number;
  bottom: number;
}

/** Something drawn: a run of words, a field or a control. */
export interface Drawn<Node = unknown> {
  /** Its words, shortened, or what it is (`input "Code it shows"`). */
  what: string;
  /** Where it is, as the tag and class of its element and two of its parents. */
  where: string;
  /** The layer it is painted in (`layerOf`): only things in one layer are compared. */
  layer: Node;
  /** The block its words flow in: the lines of one block may touch by their leading, so they are
   *  never compared with each other. A field or control is a block of its own. */
  flow: Node;
  /** Its element: a box is never compared with anything inside it. */
  element: Node;
  /** What it covers: a box per line of words, or the control's box. */
  boxes: Box[];
}

/** Something that reaches past the page's left or right side. */
export interface PastTheSide {
  where: string;
  left: number;
  right: number;
}

export interface LayoutProblems {
  /** The viewport's width and height. */
  width: number;
  height: number;
  /** How wide the page is: wider than the viewport, it scrolls sideways. */
  pageWidth: number;
  pastTheSides: PastTheSide[];
  collisions: Array<[Drawn, Drawn]>;
}

/** Below a pixel, boxes touch rather than overlap (rounding, hairlines). */
export const TOLERANCE = 1;

/** The share of a line's box, at its top and again at its bottom, that is leading rather than
 *  letters: lines of tight type may overlap there without their letters touching. */
export const LEADING = 0.2;

/** At most this many of each problem are named; the count says how many there were. */
const NAMED = 8;

/** Two boxes overlap by more than the tolerance across and down. */
export function overlap(a: Box, b: Box): boolean {
  const across = Math.min(a.right, b.right) - Math.max(a.left, b.left);
  const down = Math.min(a.bottom, b.bottom) - Math.max(a.top, b.top);
  return across > TOLERANCE && down > TOLERANCE;
}

/** Every pair drawn over each other: in the same layer, not in the same flow, and neither inside
 *  the other (`holds(outer, inner)`). */
export function collisions<Node>(drawn: readonly Drawn<Node>[], holds: (outer: Node, inner: Node) => boolean): Array<[Drawn<Node>, Drawn<Node>]> {
  const found: Array<[Drawn<Node>, Drawn<Node>]> = [];
  for (const [i, a] of drawn.entries()) {
    for (const b of drawn.slice(i + 1)) {
      if (a.layer !== b.layer || a.flow === b.flow) continue;
      if (a.element === b.element || holds(a.element, b.element) || holds(b.element, a.element)) continue;
      if (a.boxes.some((x) => b.boxes.some((y) => overlap(x, y)))) found.push([a, b]);
    }
  }
  return found;
}

/** The problems in words, one line each, or nothing when there are none. */
export function describe(problems: LayoutProblems): string | undefined {
  const lines: string[] = [];
  const px = (n: number) => `${Math.round(n)} px`;
  if (problems.pageWidth > problems.width + TOLERANCE) {
    lines.push(`It scrolls sideways: the page is ${px(problems.pageWidth)} wide in a ${px(problems.width)} viewport.`);
  }
  for (const past of problems.pastTheSides.slice(0, NAMED)) {
    lines.push(`Past the side: ${past.where} spans ${px(past.left)} to ${px(past.right)}.`);
  }
  if (problems.pastTheSides.length > NAMED) lines.push(`… and ${problems.pastTheSides.length - NAMED} more past the side.`);
  for (const [a, b] of problems.collisions.slice(0, NAMED)) {
    lines.push(`Drawn over each other: ${a.what} (${a.where}) and ${b.what} (${b.where}).`);
  }
  if (problems.collisions.length > NAMED) lines.push(`… and ${problems.collisions.length - NAMED} more drawn over each other.`);
  if (lines.length === 0) return undefined;
  return [`The layout at ${px(problems.width)} by ${px(problems.height)}:`, ...lines.map((line) => `- ${line}`)].join("\n");
}

/** Waits until the story stands still: its fonts loaded, everything that rises into view as it is
 *  scrolled to risen (the page is scrolled through once, then back to its top), and every running
 *  animation that ends ended, for at most `wait` ms. Endless ones (a pulse) are left running, and
 *  paused ones (a chart waiting to be scrolled to) paused. */
export async function settle(win: Window, wait = 3_000): Promise<void> {
  const doc = win.document;
  await doc.fonts.ready;
  const step = Math.max(1, win.innerHeight / 2);
  for (let y = step; y < doc.documentElement.scrollHeight; y += step) {
    win.scrollTo(0, y);
    await frame(win);
  }
  win.scrollTo(0, 0);
  await frame(win);
  const ending = doc
    .getAnimations()
    .filter((animation) => animation.playState === "running" && Number.isFinite(Number(animation.effect?.getComputedTiming().endTime)));
  await Promise.race([Promise.allSettled(ending.map((animation) => animation.finished)), new Promise((done) => win.setTimeout(done, wait))]);
  await frame(win);
}

/** Reads the page as it stands and returns what is wrong with its layout. */
export function layoutProblems(doc: Document): LayoutProblems {
  const root = doc.documentElement;
  const width = root.clientWidth;
  const drawn = [...words(doc), ...controls(doc)];
  return {
    width,
    height: root.clientHeight,
    pageWidth: root.scrollWidth,
    pastTheSides: pastTheSides(doc, width),
    collisions: collisions<Element>(drawn, (outer, inner) => outer.contains(inner)),
  };
}

/** Settles the page, then throws an error naming every problem with its layout. */
export async function checkLayout(win: Window): Promise<void> {
  await settle(win);
  const problems = describe(layoutProblems(win.document));
  if (problems) throw new Error(problems);
}

function frame(win: Window): Promise<void> {
  return new Promise((done) => win.requestAnimationFrame(() => done()));
}

/** Seen: displayed, not hidden, and not fully transparent, nor anything around it. */
function seen(element: Element): boolean {
  return element.checkVisibility({ opacityProperty: true, visibilityProperty: true });
}

/** The tag and first class of an element and two of its parents, as a selector reads. */
function whereOf(element: Element): string {
  const parts: string[] = [];
  for (let at: Element | null = element; at && at !== at.ownerDocument.body && parts.length < 3; at = at.parentElement) {
    // Svelte's scoping classes (svelte-xxxx) name nothing.
    const named = [...at.classList].find((name) => !name.startsWith("svelte-"));
    parts.unshift(named ? `${at.localName}.${named}` : at.localName);
  }
  return parts.join(" > ");
}

/** The layer an element is painted in: the nearest element, itself included, that is taken out of
 *  the flow to sit over it (absolute or fixed, raised by a z-index, or in the top layer: a modal
 *  dialog, an open popover), or the page. What sits in a layer of its own is meant to cover what is
 *  under it, so only things in the same layer are compared. */
function layerOf(element: Element): Element {
  for (let at: Element | null = element; at; at = at.parentElement) {
    if (at === at.ownerDocument.documentElement) return at;
    const style = getComputedStyle(at);
    const parent = at.parentElement ? getComputedStyle(at.parentElement).display : "";
    if (style.position === "absolute" || style.position === "fixed") return at;
    const inFlexOrGrid = /flex|grid/.test(parent);
    if (style.zIndex !== "auto" && (style.position !== "static" || inFlexOrGrid)) return at;
    if (at.matches(":modal, :popover-open")) return at;
  }
  return element.ownerDocument.documentElement;
}

/** The block an element's words flow in: the nearest element, itself included, that is not inline. */
function flowOf(element: Element): Element {
  for (let at: Element | null = element; at; at = at.parentElement) {
    const display = getComputedStyle(at).display;
    if (display !== "inline" && display !== "contents") return at;
  }
  return element.ownerDocument.documentElement;
}

/** The part of the page that what `from` holds can be seen in: inside `from` and every parent of
 *  it that clips what overflows it (the page itself aside, so a page that hides its overflow is still
 *  checked). Words are clipped by their own element (an id cut short with an ellipsis); a control's
 *  box only by its parents. */
function clipOf(from: Element | null): Box {
  let clip: Box = { left: -Infinity, top: -Infinity, right: Infinity, bottom: Infinity };
  for (let at = from; at && at !== at.ownerDocument.body && at !== at.ownerDocument.documentElement; at = at.parentElement) {
    const style = getComputedStyle(at);
    if (style.overflowX === "visible" && style.overflowY === "visible") continue;
    const box = at.getBoundingClientRect();
    clip = {
      left: Math.max(clip.left, box.left),
      top: Math.max(clip.top, box.top),
      right: Math.min(clip.right, box.right),
      bottom: Math.min(clip.bottom, box.bottom),
    };
  }
  return clip;
}

function within(box: Box, clip: Box): Box | undefined {
  const cut = {
    left: Math.max(box.left, clip.left),
    top: Math.max(box.top, clip.top),
    right: Math.min(box.right, clip.right),
    bottom: Math.min(box.bottom, clip.bottom),
  };
  return cut.right - cut.left > TOLERANCE && cut.bottom - cut.top > TOLERANCE ? cut : undefined;
}

/** Every run of visible words: a box per line it takes, its leading trimmed. */
function words(doc: Document): Drawn<Element>[] {
  const found: Drawn<Element>[] = [];
  const walker = doc.createTreeWalker(doc.body, NodeFilter.SHOW_TEXT);
  const range = doc.createRange();
  for (let node = walker.nextNode(); node; node = walker.nextNode()) {
    const text = node.textContent ?? "";
    const parent = node.parentElement;
    if (!parent || !/\S/.test(text) || parent.closest("script, style, noscript, template, title") || !seen(parent)) continue;
    range.selectNodeContents(node);
    const clip = clipOf(parent);
    const boxes = [...range.getClientRects()]
      .map((line) => ({ left: line.left, right: line.right, top: line.top + line.height * LEADING, bottom: line.bottom - line.height * LEADING }))
      .map((line) => within(line, clip))
      .filter((line): line is Box => line !== undefined);
    if (boxes.length === 0) continue;
    const short = text.trim().replace(/\s+/g, " ");
    found.push({
      what: `"${short.length > 40 ? `${short.slice(0, 39)}…` : short}"`,
      where: whereOf(parent),
      layer: layerOf(parent),
      flow: flowOf(parent),
      element: parent,
      boxes,
    });
  }
  return found;
}

/** Every visible field and control. */
function controls(doc: Document): Drawn<Element>[] {
  const found: Drawn<Element>[] = [];
  for (const element of doc.body.querySelectorAll("input:not([type='hidden']), select, textarea, button")) {
    if (!seen(element)) continue;
    const box = within(element.getBoundingClientRect(), clipOf(element.parentElement));
    if (!box) continue;
    const label = element.getAttribute("aria-label") ?? (element as HTMLInputElement).labels?.[0]?.textContent ?? element.textContent ?? "";
    found.push({
      what: `${element.localName} "${label.trim().replace(/\s+/g, " ").slice(0, 40)}"`,
      where: whereOf(element),
      layer: layerOf(element),
      flow: element,
      element,
      boxes: [box],
    });
  }
  return found;
}

/** Every visible element that reaches past the page's left or right side while nothing inside it
 *  does: what is too wide, rather than everything it pushes out. Inside a parent that clips or
 *  scrolls its overflow nothing widens the page, and a fixed layer wholly off to one side (a closed
 *  drawer) is out of sight on purpose. */
function pastTheSides(doc: Document, width: number): PastTheSide[] {
  const found: PastTheSide[] = [];
  /** Whether the element, or anything inside it, reaches past a side. */
  const visit = (element: Element, fixed: boolean): boolean => {
    const style = getComputedStyle(element);
    if (style.display === "none") return false;
    const inFixed = fixed || style.position === "fixed";
    const box = element.getBoundingClientRect();
    const sized = box.width > TOLERANCE && box.height > TOLERANCE;
    const pastRight = box.right > width + TOLERANCE && (box.left < width || !inFixed);
    const pastLeft = box.left < -TOLERANCE && box.right > 0;
    const past = sized && style.visibility !== "hidden" && (pastRight || pastLeft);
    let inside = false;
    if (style.overflowX === "visible") {
      for (const child of element.children) inside = visit(child, inFixed) || inside;
    }
    if (past && !inside) found.push({ where: whereOf(element), left: box.left, right: box.right });
    return past || inside;
  };
  for (const child of doc.body.children) visit(child, false);
  return found;
}
