// Every value of every variant axis a component declares has its own `[data-<axis>="<value>"]`
// rule in the component's CSS, or, for an axis whose colours are data (components D8), a variant in
// the token build's list that carries it; and neither selects a value the component does not
// declare. The data and the look cannot drift apart.

import { expect } from "vitest";
import type { ComponentMeta } from "../catalog/types.ts";

/** A component's variants as the token build lists them (tokens/build/variants.ts): the axes in
 *  their order, and each variant's axis values joined by `-`. */
export interface VariantData {
  axes: readonly string[];
  variants: readonly string[];
}

export function expectVariantsStyled(meta: ComponentMeta, source: string, data?: VariantData): void {
  for (const [axis, { values }] of Object.entries(meta.variants)) {
    const at = data?.axes.indexOf(axis) ?? -1;
    if (data && at >= 0) {
      const carried = new Set(data.variants.map((v) => v.split("-")[at]));
      for (const value of Object.keys(values)) {
        expect([...carried], `${meta.name}: no variant in its token data carries ${axis}="${value}"`).toContain(value);
      }
      for (const used of carried) {
        expect(Object.keys(values), `${meta.name}: its token data has ${axis}="${used}", which its variants do not declare`).toContain(used);
      }
      continue;
    }
    for (const value of Object.keys(values)) {
      expect(source, `${meta.name}: no CSS rule selects [data-${axis}="${value}"]`).toContain(
        `[data-${axis}="${value}"]`,
      );
    }
    for (const [, used] of source.matchAll(new RegExp(`\\[data-${axis}="([^"]+)"\\]`, "g"))) {
      expect(Object.keys(values), `${meta.name}: the CSS selects ${axis}="${used}", which its variants do not declare`).toContain(used);
    }
  }
}
