<!-- Donut: the parts of one whole as a ring, each part in the next chart colour, its total in the middle and every part named in the legend. Its variants are in Donut.variants.ts. -->
<script lang="ts">
  import type { HTMLAttributes } from "svelte/elements";
  import { meta, type DonutSize } from "./Donut.variants.ts";

  export interface Part {
    label: string;
    value: number;
    valueText: string;
  }

  interface Props extends Omit<HTMLAttributes<HTMLElement>, "children"> {
    parts: Part[];
    label: string;
    total: string;
    size?: DonutSize;
  }

  let { parts, label, total, size = meta.variants.size.default, ...rest }: Props = $props();

  // A circle of circumference 100, so each part's length is its percent.
  const sum = $derived(parts.reduce((all, part) => all + Math.max(part.value, 0), 0));
  const arcs = $derived.by(() => {
    let start = 0;
    return parts.map((part) => {
      const length = sum > 0 ? (Math.max(part.value, 0) / sum) * 100 : 0;
      const arc = { part, length, offset: 25 - start };
      start += length;
      return arc;
    });
  });
</script>

<figure {...rest} class="donut" data-size={size}>
  <svg viewBox="0 0 42 42" role="img" aria-label="{label}: {total}">
    <circle class="ring" cx="21" cy="21" r="15.9155" stroke-width="5" />
    {#each arcs as arc, index (arc.part.label)}
      <circle
        class="arc"
        data-series={(index % 4) + 1}
        cx="21"
        cy="21"
        r="15.9155"
        stroke-width="5"
        stroke-dasharray="{arc.length} {100 - arc.length}"
        stroke-dashoffset={arc.offset}
      />
    {/each}
    <text class="total" x="21" y="23" text-anchor="middle" font-size="7">{total}</text>
  </svg>
  <figcaption>
    <span class="name">{label}</span>
    <ul class="legend">
      {#each parts as part, index (part.label)}
        <li data-series={(index % 4) + 1}><span class="swatch" aria-hidden="true"></span>{part.label} <span class="value">{part.valueText}</span></li>
      {/each}
    </ul>
  </figcaption>
</figure>

<style>
  .donut {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-s);
    align-items: center;
    margin: 0;
  }

  .donut[data-size="small"] svg {
    inline-size: var(--cl-space-2xl);
  }

  .donut[data-size="large"] svg {
    inline-size: var(--cl-space-3xl);
  }

  .ring {
    fill: none;
    stroke: var(--cl-color-bg-soft);
  }

  .arc {
    fill: none;
    stroke: var(--series);
    animation: appear calc(var(--cl-duration-normal) * 4) var(--cl-easing-standard) both;
  }

  .total {
    fill: var(--cl-color-fg-default);
    font-weight: var(--cl-weight-bold);
  }

  [data-series="1"] {
    --series: var(--cl-color-chart-series-1);
  }

  [data-series="2"] {
    --series: var(--cl-color-chart-series-2);
  }

  [data-series="3"] {
    --series: var(--cl-color-chart-series-3);
  }

  [data-series="4"] {
    --series: var(--cl-color-chart-series-4);
  }

  figcaption {
    display: grid;
    gap: var(--cl-space-2xs);
  }

  .name {
    font: var(--cl-type-label);
  }

  .legend {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    list-style: none;
    font: var(--cl-type-small);
  }

  .legend li {
    display: flex;
    gap: var(--cl-space-2xs);
    align-items: center;
  }

  .swatch {
    inline-size: var(--cl-space-xs);
    block-size: var(--cl-space-xs);
    border-radius: var(--cl-radius-s);
    background: var(--series);
  }

  .value {
    color: var(--cl-color-fg-muted);
  }

  @keyframes appear {
    from {
      opacity: 0;
    }
  }
</style>
