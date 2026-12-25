// The palette, generated (ui.md U20, components D7): each of the operator's colours, and the
// neutral and warning scales beside them, as one 12-step scale from the lightest (1) to the darkest
// (12), written to src/coldlight/tokens/primitive/palette.tokens.json, which Style Dictionary reads.
//
// The source, primitive/palette.seeds.json, names each scale's seed (the operator's colour) and the
// steps it keeps: the values the approved look uses (apps/web/design, 2026-12-15), pinned to their step
// numbers so a change to one never renumbers the others. Every other step is generated in OKLCH,
// between the nearest kept steps on either side, so the scale runs evenly from light to dark. A
// scale must keep its first and last step; the build refuses one that does not, one whose lightness
// does not fall from step to step, and a seed that is not one of its steps.
//
// The translucent layers (glass, washes, sheens, waves, the overlay, the shadows) are kept as they
// are written: they are colours with an alpha, not steps of a scale. The tints are colours with an
// alpha too, but each is a step of a scale (or, for the shade under everything, a colour named in
// the file) at an opacity: a glow, a glass fill, a bevel's light and shade, a backdrop's halo. They
// follow the seeds, so a seed set (palette.<name>.seeds.json, a white-label palette) brings its
// own glows and glass without a line of its own.

import Color from "colorjs.io";

export const STEPS = 12;

/** One scale as the seeds file writes it. */
export interface ScaleSeed {
  /** What the scale is for, in a sentence: the catalog shows it. */
  about: string;
  /** The operator's colour the scale is built around, if it has one; it must be a kept step. */
  seed?: string;
  /** Kept steps, by step number: the values the approved look uses. */
  keep: Record<string, string>;
}

/** A tint: a step of a scale (`spring.2`), or a colour written in the file, at an opacity. */
export interface TintSeed {
  of: string;
  alpha: number;
  about: string;
}

export interface Seeds {
  scales: Record<string, ScaleSeed>;
  /** Colours with an alpha, by name, each with what it is for. */
  translucent: Record<string, { value: string; about: string }>;
  /** Steps of the scales at an opacity, by name, each with what it is for. */
  tints?: Record<string, TintSeed>;
}

/** A colour at an opacity, as `rgba(r, g, b, a)`: the form the build reads an alpha from. */
export function rgba(color: string, alpha: number): string {
  const [r, g, b] = new Color(color).to("srgb").toGamut({ space: "srgb" }).coords.map((c) => Math.round((c ?? 0) * 255));
  return `rgba(${r}, ${g}, ${b}, ${Number(alpha.toFixed(3))})`;
}

/** Every tint, from the scales already generated, or why one cannot be made. */
export function tints(seeds: Seeds, scales: Record<string, Step[]>): Record<string, { value: string; about: string }> {
  const out: Record<string, { value: string; about: string }> = {};
  for (const [name, tint] of Object.entries(seeds.tints ?? {})) {
    if (!(tint.alpha >= 0 && tint.alpha <= 1)) throw new Error(`tint ${name}: its alpha ${tint.alpha} is not from 0 to 1.`);
    const step = /^([a-z-]+)\.(\d+)$/.exec(tint.of);
    let base: string;
    if (step) {
      const found = scales[step[1] as string]?.[Number(step[2]) - 1];
      if (!found) throw new Error(`tint ${name}: ${tint.of} is not a step of a scale in this file.`);
      base = found.hex;
    } else if (/^#[0-9a-f]{6}$/i.test(tint.of)) {
      base = tint.of;
    } else {
      throw new Error(`tint ${name}: "of" is a step (spring.2) or a #rrggbb colour, not ${tint.of}.`);
    }
    out[name] = { value: rgba(base, tint.alpha), about: tint.about };
  }
  return out;
}

/** One generated step. */
export interface Step {
  hex: string;
  /** `seed`: the operator's colour; `kept`: a value the approved look uses; `generated`: between them. */
  source: "seed" | "kept" | "generated";
}

const hex = (color: Color): string => color.to("srgb").toGamut({ space: "srgb" }).toString({ format: "hex", collapse: false });

const lightness = (value: string): number => new Color(value).to("oklch").coords[0] ?? 0;

/** Every step of one scale, 1 to 12, or why it cannot be built. */
export function scale(name: string, seed: ScaleSeed): Step[] {
  const kept = new Map<number, string>();
  for (const [key, value] of Object.entries(seed.keep)) {
    const step = Number(key);
    if (!Number.isInteger(step) || step < 1 || step > STEPS) {
      throw new Error(`${name}: step ${key} is not a step from 1 to ${STEPS}.`);
    }
    kept.set(step, new Color(value).to("srgb").toString({ format: "hex", collapse: false }));
  }
  if (!kept.has(1) || !kept.has(STEPS)) {
    throw new Error(`${name}: a scale keeps its first and last step (1 and ${STEPS}); the steps between are generated.`);
  }
  const seedHex = seed.seed ? new Color(seed.seed).to("srgb").toString({ format: "hex", collapse: false }) : undefined;
  if (seedHex && ![...kept.values()].includes(seedHex)) {
    throw new Error(`${name}: its seed ${seed.seed} has to be one of its kept steps.`);
  }
  const keptSteps = [...kept.keys()].sort((a, b) => a - b);
  const steps: Step[] = [];
  for (let step = 1; step <= STEPS; step++) {
    const value = kept.get(step);
    if (value) {
      steps.push({ hex: value, source: value === seedHex ? "seed" : "kept" });
      continue;
    }
    const lighter = Math.max(...keptSteps.filter((s) => s < step));
    const darker = Math.min(...keptSteps.filter((s) => s > step));
    const between = new Color(kept.get(lighter) as string).range(new Color(kept.get(darker) as string), { space: "oklch", hue: "shorter" });
    steps.push({ hex: hex(between((step - lighter) / (darker - lighter))), source: "generated" });
  }
  steps.forEach((step, i) => {
    const previous = steps[i - 1];
    if (previous && lightness(step.hex) >= lightness(previous.hex)) {
      throw new Error(
        `${name}: step ${i + 1} (${step.hex}) is not darker than step ${i} (${previous.hex}). ` +
          "Kept steps run from the lightest (1) to the darkest (12); move the value to its place.",
      );
    }
  });
  return steps;
}

/** The DTCG tree Style Dictionary reads: `palette.<scale>.<step>`, `palette.translucent.<name>` and
 *  `palette.tint.<name>`. */
export function paletteTokens(seeds: Seeds, from = "palette.seeds.json"): Record<string, unknown> {
  const palette: Record<string, unknown> = {};
  const scales: Record<string, Step[]> = {};
  for (const [name, seed] of Object.entries(seeds.scales)) {
    const steps = scale(name, seed);
    scales[name] = steps;
    const seedStep = steps.findIndex((s) => s.source === "seed") + 1;
    palette[name] = {
      $type: "color",
      $description: seedStep ? `${seed.about} Its seed, ${seed.seed}, is step ${seedStep}.` : seed.about,
      ...Object.fromEntries(
        steps.map((s, i) => [
          String(i + 1),
          { $value: s.hex, $extensions: { "coldlight.palette": { source: s.source } } },
        ]),
      ),
    };
  }
  palette.translucent = {
    $type: "color",
    $description: "Colours with an alpha, for layers over the page: glass, the washes, sheens and waves, the overlay and the shadows.",
    ...Object.fromEntries(
      Object.entries(seeds.translucent).map(([name, t]) => [name, { $value: t.value, $description: t.about }]),
    ),
  };
  palette.tint = {
    $type: "color",
    $description: "Steps of the scales at an opacity: glows, glass, the light and shade of a bevel, a backdrop's halos and grid.",
    ...Object.fromEntries(Object.entries(tints(seeds, scales)).map(([name, t]) => [name, { $value: t.value, $description: t.about }])),
  };
  return {
    $description: `Generated by apps/web/scripts/tokens/palette.ts from ${from}. Do not edit.`,
    palette,
  };
}
