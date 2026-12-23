// What every story is drawn in (ADR 0018): two widths, a phone's and a computer's, and the two
// modes, light and dark. Storybook offers them in its toolbar (.storybook/preview.ts); the story run
// draws every story in each pair, one Vitest project per pair (vite.config.ts); a story that is about
// one width pins it with `globals={at.phone}`.

/** Each width, as Storybook's viewport options take it. */
export const viewports = {
  phone: { name: "Phone (390 × 844)", styles: { width: "390px", height: "844px" }, type: "mobile" },
  computer: { name: "Computer (1280 × 800)", styles: { width: "1280px", height: "800px" }, type: "desktop" },
} as const;

export type ViewportName = keyof typeof viewports;

/** A story's globals that draw it at one width. */
export const at: Record<ViewportName, { viewport: { value: ViewportName; isRotated: false } }> = {
  phone: { viewport: { value: "phone", isRotated: false } },
  computer: { viewport: { value: "computer", isRotated: false } },
};

/** The page's modes (data-mode, ui.md U20), as the preview's `theme` global takes them. */
export const modes = ["light", "dark"] as const;

export type Mode = (typeof modes)[number];
