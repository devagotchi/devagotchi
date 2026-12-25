// WCAG 2.2 contrast between two colours (https://www.w3.org/TR/WCAG22/#dfn-contrast-ratio), and
// what a colour with an alpha looks like over what it is drawn on (`over`), so glass and anything
// translucent is measured as it is seen: over the lightest and darkest stop of what is behind it.

interface Rgba {
  r: number;
  g: number;
  b: number;
  a: number;
}

/** A colour as `#rrggbb` or `rgba(r, g, b, a)` (the two forms the token build writes). */
export function parse(color: string): Rgba {
  const value = color.trim().toLowerCase();
  const hex = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/.exec(value);
  if (hex) return { r: Number.parseInt(hex[1] as string, 16), g: Number.parseInt(hex[2] as string, 16), b: Number.parseInt(hex[3] as string, 16), a: 1 };
  const rgba = /^rgba?\(\s*([\d.]+)\s*,\s*([\d.]+)\s*,\s*([\d.]+)\s*(?:,\s*([\d.]+)\s*)?\)$/.exec(value);
  if (rgba) return { r: Number(rgba[1]), g: Number(rgba[2]), b: Number(rgba[3]), a: rgba[4] === undefined ? 1 : Number(rgba[4]) };
  throw new Error(`contrast: ${color} is neither #rrggbb nor rgba(); the contrast checks take only those`);
}

function toHex({ r, g, b }: Rgba): string {
  return `#${[r, g, b].map((c) => Math.round(Math.min(255, Math.max(0, c))).toString(16).padStart(2, "0")).join("")}`;
}

/** What `top` looks like drawn over `under` (each `#rrggbb` or `rgba()`): `#rrggbb`. Layers are
 *  composited first to last, the first the furthest back, which must be opaque. */
export function over(...layers: string[]): string {
  const [first, ...rest] = layers.map(parse);
  if (!first) throw new Error("contrast: over() needs at least one colour");
  if (first.a < 1) throw new Error(`contrast: the furthest layer (${layers[0]}) has to be opaque: there is nothing behind it to see`);
  let at = first;
  for (const top of rest) {
    at = { r: top.r * top.a + at.r * (1 - top.a), g: top.g * top.a + at.g * (1 - top.a), b: top.b * top.a + at.b * (1 - top.a), a: 1 };
  }
  return toHex(at);
}

function channel(c: number): number {
  const v = c / 255;
  return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
}

function luminance(color: string): number {
  const c = parse(color);
  if (c.a < 1) {
    throw new Error(`contrast: ${color} has an alpha; measure it over what it is drawn on (over()), never alone`);
  }
  return 0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b);
}

export function contrast(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
}
