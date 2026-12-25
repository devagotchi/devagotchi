// The effects tier (ADR 0015 point 2): how much of the depth, glass, glow and motion a page draws,
// `data-fx` on its root. The person's choice wins; without one, `lite` when the browser asks to save
// data or reports less than 4 GB of memory, else `standard`. (Less transparency is a media query the
// tokens answer themselves, in every tier.) A section may ask for `full` with data-fx="full"; it gets
// it only where the page is not lite (tokens.css). What each tier may draw in one viewport is
// tokens/build/recipes.ts `tiers`, checked in every story (testing/effects.ts).

import { tiers, type TierName } from "../tokens/build/recipes.ts";

/** The attribute that carries the tier. */
export const TIER_ATTRIBUTE = "data-fx";

/** What the browser says about the device, as far as the tier cares. */
export interface Device {
  saveData?: boolean;
  /** In gigabytes, rounded down by the browser (Chromium's navigator.deviceMemory). */
  memory?: number;
}

/** The device as this browser reports it; a browser that reports nothing is taken as able. */
export function device(nav: Navigator | undefined = typeof navigator === "undefined" ? undefined : navigator): Device {
  const n = nav as (Navigator & { connection?: { saveData?: boolean }; deviceMemory?: number }) | undefined;
  return { saveData: n?.connection?.saveData, memory: n?.deviceMemory };
}

/** The tier a page gets when the person has not chosen one. */
export function defaultTier(of: Device): TierName {
  return of.saveData || (of.memory !== undefined && of.memory < 4) ? "lite" : "standard";
}

/** Whether a name is a tier. */
export function isTier(name: string | null | undefined): name is TierName {
  return tiers.some((tier) => tier.name === name);
}

/** Sets the page's tier: the person's choice, else the default for this device. Returns it. */
export function applyTier(root: HTMLElement, chosen?: string | null, of: Device = device()): TierName {
  const tier = isTier(chosen) ? chosen : defaultTier(of);
  if (tier === "standard") root.removeAttribute(TIER_ATTRIBUTE);
  else root.setAttribute(TIER_ATTRIBUTE, tier);
  return tier;
}
