// The effects check every story gets in the story run (ADR 0015 point 2, ADR 0018 point 2): what one
// viewport draws stays within its tier's budget (tokens/build/recipes.ts `tiers`): blurred layers
// (backdrop-filter), SVG-filtered elements and endless animations playing. And two rules of where
// glass may be: never inside a list's rows, which scroll (ADR 0015), and a glass family only over a
// backdrop (ADR 0014 point 5). `.storybook/preview.ts` runs `checkEffects` after the layout check.
// The decisions (`effectsProblems`) are a plain function over what was counted, tested beside it.

import { tiers } from "../tokens/build/recipes.ts";

/** What one viewport draws, as counted. */
export interface Drawn {
  tier: string;
  blurred: string[];
  filtered: string[];
  loops: string[];
  /** Blurred elements inside a list's rows. */
  blurredInRows: string[];
  /** Glass family scopes with no backdrop under them. */
  bareGlass: string[];
}

/** What is wrong, one line each, or nothing. */
export function effectsProblems(drawn: Drawn): string[] {
  const tier = tiers.find((t) => t.name === drawn.tier) ?? tiers.find((t) => t.name === "standard");
  if (!tier) return [`No effects tier is called ${drawn.tier}.`];
  const lines: string[] = [];
  const over = (what: string, found: string[], budget: number) => {
    if (found.length > budget) lines.push(`${found.length} ${what} in one viewport; the ${tier.name} tier allows ${budget}: ${found.slice(0, 6).join(", ")}.`);
  };
  over("blurred layers (backdrop-filter)", drawn.blurred, tier.blurred);
  over("SVG-filtered elements", drawn.filtered, tier.filtered);
  over("endless animations playing", drawn.loops, tier.loops);
  for (const where of drawn.blurredInRows) lines.push(`Glass inside a list's row (${where}): only what floats blurs, never what scrolls.`);
  for (const where of drawn.bareGlass) lines.push(`A glass family with no backdrop under it (${where}): give the section a data-backdrop.`);
  return lines;
}

function whereOf(element: Element): string {
  const named = [...element.classList].find((name) => !name.startsWith("svelte-"));
  const scope = element.getAttribute("data-surface") ?? element.getAttribute("data-depth") ?? element.getAttribute("data-family");
  return `${element.localName}${named ? `.${named}` : ""}${scope ? `[${scope}]` : ""}`;
}

function inView(element: Element, win: Window): boolean {
  const box = element.getBoundingClientRect();
  return box.width > 0 && box.height > 0 && box.right > 0 && box.bottom > 0 && box.left < win.innerWidth && box.top < win.innerHeight;
}

/** Counts what the page draws in its viewport now. */
export function countEffects(win: Window): Drawn {
  const doc = win.document;
  // The page's tier, or full where a section in view asks for it and the page is not lite.
  const page = doc.documentElement.dataset.fx ?? "standard";
  const asksFull = page !== "lite" && [...doc.querySelectorAll('[data-fx="full"]')].some((section) => inView(section, win));
  const drawn: Drawn = { tier: asksFull ? "full" : page, blurred: [], filtered: [], loops: [], blurredInRows: [], bareGlass: [] };
  for (const element of doc.body.querySelectorAll("*")) {
    const style = win.getComputedStyle(element);
    const blur = style.backdropFilter && style.backdropFilter !== "none" ? style.backdropFilter : "";
    if (blur && element.closest("li, tr, [role='listitem'], [role='row'], [role='option']")) drawn.blurredInRows.push(whereOf(element));
    if (!inView(element, win)) continue;
    if (blur) drawn.blurred.push(whereOf(element));
    if (style.filter.includes("url(")) drawn.filtered.push(whereOf(element));
  }
  for (const scope of doc.querySelectorAll('[data-family="glass"]')) {
    if (!scope.closest('[data-backdrop]:not([data-backdrop="none"])')) drawn.bareGlass.push(whereOf(scope));
  }
  for (const animation of doc.getAnimations?.() ?? []) {
    const target = (animation.effect as KeyframeEffect | null)?.target;
    const endless = animation.effect?.getComputedTiming().iterations === Infinity;
    if (endless && animation.playState === "running" && target && inView(target, win)) drawn.loops.push(whereOf(target));
  }
  return drawn;
}

/** Throws an error naming every effect over its budget, or glass where it may not be. */
export function checkEffects(win: Window): void {
  const problems = effectsProblems(countEffects(win));
  if (problems.length) throw new Error(["The effects:", ...problems.map((line) => `- ${line}`)].join("\n"));
}
