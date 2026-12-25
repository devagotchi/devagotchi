<!-- Waterfall: one piece of work and every step inside it on one time line, a row a step: its name nested by depth, its bar where and for how long it ran (coloured by its kind, a hop timed as a whole hatched), and its times in words. Its variants are in Waterfall.variants.ts. -->
<script lang="ts">
  import type { HTMLAttributes } from "svelte/elements";
  import { formatMs, marks, meta, place, type WaterfallDensity, type WaterfallStep, type WaterfallWords } from "./Waterfall.variants.ts";

  interface Props extends Omit<HTMLAttributes<HTMLDivElement>, "children"> {
    label: string;
    steps: WaterfallStep[];
    total?: number;
    words: WaterfallWords;
    formatTime?: (ms: number) => string;
    density?: WaterfallDensity;
  }

  let { label, steps, total, words, formatTime = formatMs, density = meta.variants.density.default, ...rest }: Props = $props();

  const id = $props.id();
  const end = $derived(total ?? Math.max(0, ...steps.map((step) => step.start + step.duration)));
  const hatched = $derived(steps.some((step) => step.whole));
  /** A name's pieces, each ending where it may break when it wraps: after `_`, `/`, `.` or a space. */
  const pieces = (name: string) => name.split(/(?<=[_/. ])/);
</script>

<div {...rest} class="waterfall" data-density={density}>
  {#if steps.length === 0}
    <p class="empty">{words.empty ?? ""}</p>
  {:else}
    <table class="table" aria-describedby={hatched ? `${id}-whole` : undefined}>
      <caption class="caption">{label}</caption>
      <colgroup>
        <col class="col-step" />
        <col class="col-bar" />
        <col class="col-time col-start" />
        <col class="col-time" />
      </colgroup>
      <thead>
        <tr>
          <th scope="col" class="head">{words.step}</th>
          <td class="scale" aria-hidden="true">
            <span class="ruler">
              {#each marks(end) as mark, index (index)}
                <span class="mark" style:--at={end > 0 ? mark / end : 0}>{formatTime(mark)}</span>
              {/each}
            </span>
          </td>
          <th scope="col" class="head time start">{words.start}</th>
          <th scope="col" class="head time">{words.took}</th>
        </tr>
      </thead>
      <tbody>
        {#each steps as step (step.id)}
          {@const at = place(step, end)}
          <tr class="row" data-kind={step.kind ?? meta.variants.kind.default}>
            <th scope="row" class="step" style:--depth={step.depth}>
              <span class="name"><span class="dot" aria-hidden="true"></span><span class="words">{#each pieces(step.name) as piece, index (index)}{piece}<wbr />{/each}</span></span>
              <span class="detail">{words.kinds[step.kind ?? "span"]}{step.detail ? ` · ${step.detail}` : ""}</span>
            </th>
            <td class="track" aria-hidden="true">
              <span class="lane">
                <span class="bar" class:whole={step.whole} style:--left={at.left} style:--width={at.width}></span>
              </span>
            </td>
            <td class="time start">{formatTime(step.start)}</td>
            <td class="time">{formatTime(step.duration)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    {#if hatched}
      <p class="note" id="{id}-whole"><span class="key" aria-hidden="true"></span>{words.whole}</p>
    {/if}
  {/if}
</div>

<style>
  .waterfall {
    container-type: inline-size;
    display: grid;
    gap: var(--cl-space-xs);
    min-inline-size: 0;
  }

  .table {
    inline-size: 100%;
    border-collapse: collapse;
    table-layout: fixed;
    font: var(--cl-type-small);
  }

  .caption {
    position: absolute;
    inline-size: var(--cl-line-thin);
    block-size: var(--cl-line-thin);
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  .col-step {
    inline-size: 36%;
  }

  .col-time {
    inline-size: 10ch;
  }

  .head {
    padding-block: var(--cl-space-3xs) var(--cl-space-2xs);
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-label);
    text-align: start;
  }

  .time {
    padding-inline-start: var(--cl-space-2xs);
    color: var(--cl-color-fg-muted);
    font-family: var(--cl-font-mono);
    font-variant-numeric: tabular-nums;
    text-align: end;
    white-space: nowrap;
  }

  .head.time {
    font: var(--cl-type-label);
  }

  .scale {
    padding-block-end: var(--cl-space-2xs);
    vertical-align: bottom;
  }

  .ruler {
    position: relative;
    display: block;
    block-size: var(--cl-space-m);
    border-block-end: var(--cl-line-thin) solid var(--cl-color-border-default);
  }

  .mark {
    position: absolute;
    inset-block-end: var(--cl-space-3xs);
    inset-inline-start: calc(var(--at) * 100%);
    color: var(--cl-color-fg-muted);
    font-family: var(--cl-font-mono);
    font-variant-numeric: tabular-nums;
    transform: translateX(-50%);
    white-space: nowrap;
  }

  .mark:first-child {
    transform: none;
  }

  .mark:last-child {
    transform: translateX(-100%);
  }

  .row {
    border-block-start: var(--cl-line-thin) solid var(--cl-color-border-default);
  }

  .row:hover {
    background: var(--cl-color-bg-soft);
  }

  .step {
    padding-block: var(--cl-space-2xs);
    padding-inline: calc(var(--depth) * var(--cl-space-s)) var(--cl-space-xs);
    font-weight: normal;
    text-align: start;
    vertical-align: middle;
  }

  .name {
    display: flex;
    gap: var(--cl-space-2xs);
    align-items: center;
    min-inline-size: 0;
    color: var(--cl-color-fg-default);
    font-family: var(--cl-font-mono);
  }

  .words {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dot {
    flex: none;
    inline-size: var(--cl-space-2xs);
    block-size: var(--cl-space-2xs);
    border-radius: var(--cl-radius-pill);
    background: var(--bar);
  }

  .detail {
    display: block;
    overflow: hidden;
    padding-inline-start: var(--cl-space-s);
    color: var(--cl-color-fg-muted);
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .track {
    vertical-align: middle;
  }

  .lane {
    position: relative;
    display: block;
    block-size: var(--cl-space-s);
    border-radius: var(--cl-radius-s);
    background: var(--cl-color-bg-soft);
  }

  .bar {
    position: absolute;
    inset-block: 0;
    inset-inline-start: calc(var(--left) * 100%);
    inline-size: calc(var(--width) * 100%);
    border-radius: var(--cl-radius-s);
    background: var(--bar);
  }

  .bar.whole,
  .key {
    border: var(--cl-line-thin) solid var(--bar);
    background: repeating-linear-gradient(to right, var(--bar) 0 var(--cl-space-3xs), transparent var(--cl-space-3xs) var(--cl-space-2xs));
  }

  .note {
    display: flex;
    gap: var(--cl-space-2xs);
    align-items: center;
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .key {
    --bar: var(--cl-color-chart-series-2);

    flex: none;
    inline-size: var(--cl-space-l);
    block-size: var(--cl-space-xs);
    border-radius: var(--cl-radius-s);
  }

  .empty {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .row[data-kind="request"] {
    --bar: var(--cl-color-accent-fg);
  }

  .row[data-kind="tool"] {
    --bar: var(--cl-color-chart-series-2);
  }

  .row[data-kind="query"] {
    --bar: var(--cl-color-chart-series-3);
  }

  .row[data-kind="outside"] {
    --bar: var(--cl-color-chart-series-4);
  }

  .row[data-kind="hop"] {
    --bar: var(--cl-color-chart-series-2);
  }

  .row[data-kind="span"] {
    --bar: var(--cl-color-fg-muted);
  }

  .waterfall[data-density="comfortable"] .step {
    padding-block: var(--cl-space-2xs);
  }

  .waterfall[data-density="compact"] .step {
    padding-block: var(--cl-space-3xs);
  }

  .waterfall[data-density="compact"] .detail {
    display: none;
  }

  .waterfall[data-density="compact"] .lane {
    block-size: var(--cl-space-xs);
  }

  /* A narrow frame keeps the name, the bar and how long it took; when it started is still read out. */
  @container (inline-size < 60ch) {
    .col-step {
      inline-size: 44%;
    }

    .col-start {
      inline-size: 0;
    }

    .start {
      position: absolute;
      inline-size: var(--cl-line-thin);
      block-size: var(--cl-line-thin);
      padding: 0;
      overflow: hidden;
      clip-path: inset(50%);
      white-space: nowrap;
    }

    .mark:nth-child(2),
    .mark:nth-child(3),
    .mark:nth-child(4) {
      display: none;
    }

    /* The name and its kind wrap rather than hide: the bar beside them is what is short. */
    .words,
    .detail {
      overflow: visible;
      white-space: normal;
      overflow-wrap: break-word;
    }
  }
</style>
