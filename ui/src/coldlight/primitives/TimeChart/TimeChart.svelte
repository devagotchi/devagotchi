<!-- TimeChart: the frame every chart over time stands in, on LayerChart (components D2). Its name; a legend whose entries hide and show each series; the plot, a LayerChart Chart over a time axis and a value axis from 0, with what the caller draws in it (marks) for the series shown, a highlight and a tooltip that follow a pointer or the arrow keys, each point read out politely; the same numbers as a Table one step away in a Disclosure; and its loading and empty states in the plot's own shape. Every colour is a chart role (tokens), LayerChart's own colours are pointed at roles, and nothing moves under reduced motion. Its time labels are measured in the font they are drawn in: centred on their ticks, flush with the plot's end where one would reach past the chart, and one that would touch another left out. Right to left, time runs from the right and the value axis stands on the right. What it is for is in TimeChart.variants.ts. -->
<script lang="ts">
  import { autoTickVals, clearStringWidths, getTextRect, getTextStyle, type AnyScale, type ChartState } from "layerchart";
  import { Axis, Chart, Text, Tooltip, type TextProps } from "layerchart/svg";
  import "layerchart/core.css";
  import "./layerchart.css";
  import type { Snippet } from "svelte";
  import type { HTMLAttributes } from "svelte/elements";
  import { reducedMotion } from "../../motion/springs.ts";
  import Disclosure from "../Disclosure/Disclosure.svelte";
  import Table from "../Table/Table.svelte";
  import {
    keptLabels,
    labelSide,
    meta,
    PLOT_SIDE,
    seriesColour,
    stepTo,
    textAnchor,
    type ShownSeries,
    type TimeChartSize,
    type TimeChartState,
    type TimeChartWords,
    type TimePoint,
    type TimeSeries,
  } from "./TimeChart.variants.ts";

  interface Props extends Omit<HTMLAttributes<HTMLElement>, "children"> {
    label: string;
    labelHidden?: boolean;
    series: TimeSeries[];
    points: TimePoint[];
    marks: Snippet<[{ series: ShownSeries[] }]>;
    words: TimeChartWords;
    summary?: string;
    formatTime?: (at: Date) => string;
    formatTick?: (at: Date) => string;
    formatValue?: (value: number) => string;
    stack?: boolean;
    state?: TimeChartState;
    size?: TimeChartSize;
  }

  const dates = new Intl.DateTimeFormat(undefined, { day: "numeric", month: "short" });
  const numbers = new Intl.NumberFormat();

  let {
    label,
    labelHidden = false,
    series,
    points,
    marks,
    words,
    summary,
    formatTime = (at: Date) => dates.format(at),
    formatTick,
    formatValue = (value: number) => numbers.format(value),
    stack = false,
    state: status = meta.variants.state.default,
    size = meta.variants.size.default,
    ...rest
  }: Props = $props();

  const id = $props.id();
  const labelId = `${id}-label`;
  const summaryId = `${id}-summary`;

  /** The series a person hid from the legend; never every one. */
  let hidden = $state<string[]>([]);
  const indexed = $derived(series.map((each, index) => ({ ...each, index })));
  const shown = $derived(indexed.filter((each) => !hidden.includes(each.key)));
  const drawn = $derived(status === "loading" ? "loading" : points.length === 0 ? "empty" : status);

  // LayerChart's series: each one's value at a point, and its chart colour.
  const chartSeries = $derived(
    shown.map((each) => ({
      key: each.key,
      label: each.label,
      value: (point: TimePoint) => point.values[each.key] ?? null,
      color: seriesColour(each.index),
    })),
  );

  function toggle(key: string) {
    if (hidden.includes(key)) hidden = hidden.filter((each) => each !== key);
    else if (shown.length > 1) hidden = [...hidden, key];
  }

  // Right to left, time runs from the right: the figure's own direction, read once it is on the page.
  let figure: HTMLElement | undefined = $state();
  let rtl = $state(false);
  $effect(() => {
    if (figure) rtl = getComputedStyle(figure).direction === "rtl";
  });

  // The chart's state, for the keyboard: the point it is on (-1 for none), shown in the chart's tooltip
  // and read out. A pointer moves the tooltip on its own and is not read out.
  let context = $state<ChartState<TimePoint> | undefined>();
  let at = $state(-1);
  const active = $derived(at >= 0 ? points[at] : undefined);

  /** A point in words: its time, then each series shown and its value there. */
  function pointText(point: TimePoint): string {
    const parts = shown.map((each) => {
      const value = point.values[each.key];
      return `${each.label} ${value === null || value === undefined ? "–" : formatValue(value)}`;
    });
    return `${formatTime(point.at)}: ${parts.join(", ")}`;
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Escape") {
      context?.tooltip.hide();
      at = -1;
      return;
    }
    const next = stepTo(event.key, at, points.length, rtl);
    if (next === undefined) return;
    event.preventDefault();
    at = next;
    const point = points[next];
    if (point) context?.tooltip.show({ data: point });
  }

  function onblur() {
    context?.tooltip.hide();
    at = -1;
  }

  // The time axis's labels, measured in the font they are drawn in (LayerChart measures them so too),
  // and again once a web font arrives, as it can draw them wider.
  let fontLoads = $state(0);
  $effect(() => {
    // Not every DOM has a font set (jsdom has none).
    const fonts = document.fonts as FontFaceSet | undefined;
    if (!fonts) return;
    const loaded = () => {
      clearStringWidths();
      fontLoads += 1;
    };
    fonts.addEventListener("loadingdone", loaded);
    return () => fonts.removeEventListener("loadingdone", loaded);
  });
  const labelStyle = $derived.by(() => {
    void fontLoads;
    return getTextStyle(figure, "lc-text lc-axis-tick-label");
  });
  const labelWidth = (words: string) => getTextRect(words, 0, 0, { style: labelStyle }).width;

  /** The time axis's ticks: LayerChart's own for the plot's width (one per 80 px, its spacing for a
   *  bottom axis), less each whose label would touch another's (`keptLabels`). */
  function timeTicks(scale: AnyScale): unknown[] {
    const width = context?.width ?? 0;
    const ticks = autoTickVals(scale, undefined, width > 0 ? Math.round(width / 80) : undefined);
    const format = formatTick ?? formatTime;
    const kept = keptLabels(
      ticks.map((tick: Date) => ({ x: Number(scale(tick)), width: labelWidth(format(tick)) })),
      width,
    );
    return ticks.filter((_, index) => kept[index]);
  }

  const fade = reducedMotion() ? 0 : 100;
  const columns = $derived([
    { key: "\u0000at", label: words.time, rowHeader: true },
    ...series.map((each) => ({ key: each.key, label: each.label, align: "end" as const })),
  ]);
</script>

{#snippet timeLabel({ props }: { props: TextProps })}
  <!-- Centred on its tick, or flush with it where it would reach past the chart (`labelSide`). -->
  {@const side = labelSide({ x: Number(props.x), width: labelWidth(String(props.value ?? "")) }, context?.width ?? 0)}
  <Text {...props} textAnchor={textAnchor(side, rtl)} />
{/snippet}

{#snippet axes()}
  <!-- Under the marks: the value grid and the time axis. -->
  <Axis placement={rtl ? "right" : "left"} format={() => ""} grid rule={false} tickMarks={false} ticks={4} />
  <Axis placement="bottom" format={(value: Date) => (formatTick ?? formatTime)(value)} rule ticks={timeTicks} tickLabel={timeLabel} />
{/snippet}

{#snippet values()}
  <!-- Over the marks, so an area never hides them: the values, inside the plot just above their grid
       lines, so the plot's edges never depend on how wide they are (a measured edge and the time
       axis's labels can chase each other). Each starts at the plot's edge and reads inwards: right to
       left, SVG reads `start` from the right, so it is `start` both ways. -->
  <Axis
    placement={rtl ? "right" : "left"}
    format={(value: number) => formatValue(value)}
    rule={false}
    tickMarks={false}
    ticks={4}
    tickLabelProps={{ textAnchor: "start", verticalAnchor: "end", dx: rtl ? -4 : 4, dy: -4 }}
  />
{/snippet}

{#snippet tip()}
  <Tooltip.Root variant="none" fadeDuration={fade} motion={reducedMotion() ? "none" : "spring"} contained="container">
    {#snippet children({ data }: { data: TimePoint })}
      <div class="tip">
        <p class="when">{formatTime(data.at)}</p>
        <ul class="values">
          {#each shown as each (each.key)}
            {@const value = data.values[each.key]}
            <li class="value" data-series={(each.index % 4) + 1} data-dash={each.index >= 4 || undefined}>
              <span class="swatch" aria-hidden="true"></span>
              <span>{each.label}</span>
              <span class="number">{value === null || value === undefined ? "–" : formatValue(value)}</span>
            </li>
          {/each}
        </ul>
      </div>
    {/snippet}
  </Tooltip.Root>
{/snippet}

{#snippet chartMarks()}
  {@render marks({ series: shown })}
{/snippet}

{#snippet numberCell(point: TimePoint, key: string)}
  {#if key === "\u0000at"}
    {formatTime(point.at)}
  {:else}
    {@const value = point.values[key]}
    {value === null || value === undefined ? "–" : formatValue(value)}
  {/if}
{/snippet}

<figure {...rest} bind:this={figure} class="time-chart cl-time-chart" data-size={size} data-state={drawn} aria-labelledby={labelId}>
  <figcaption class="label" class:unseen={labelHidden} id={labelId}>{label}</figcaption>
  {#if summary}
    <p class="summary" id={summaryId}>{summary}</p>
  {/if}

  {#if series.length > 1 && drawn === "ready"}
    <ul class="legend" aria-label={words.legend}>
      {#each indexed as each (each.key)}
        {@const on = !hidden.includes(each.key)}
        <li>
          <button
            type="button"
            class="key"
            aria-pressed={on}
            disabled={on && shown.length === 1}
            data-series={(each.index % 4) + 1}
            data-dash={each.index >= 4 || undefined}
            onclick={() => toggle(each.key)}
          >
            <span class="swatch" aria-hidden="true"></span>{each.label}
          </button>
        </li>
      {/each}
    </ul>
  {/if}

  {#if drawn === "loading"}
    <div class="plot" role="status" aria-busy="true">
      <span class="bone" aria-hidden="true"></span>
      {#if words.loading}<span class="unseen">{words.loading}</span>{/if}
    </div>
  {:else if drawn === "empty"}
    <div class="plot">
      <p class="message">{words.empty}</p>
    </div>
  {:else}
    <!-- The plot is one stop for the keyboard: the arrow keys step through its points (its drawing is
         hidden from screen readers; each point is read out below, and the table holds them all). -->
    <!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
    <div class="plot" role="group" aria-labelledby={labelId} aria-describedby={summary ? summaryId : undefined} tabindex="0" {onkeydown} {onblur}>
      <div class="drawing" aria-hidden="true">
        <Chart
          bind:context
          data={points}
          x={(point: TimePoint) => point.at}
          y={chartSeries.map((each) => each.value)}
          series={chartSeries}
          seriesLayout={stack ? "stack" : "overlap"}
          yBaseline={0}
          yNice
          xReverse={rtl}
          axis={axes}
          aboveMarks={values}
          grid={false}
          rule={false}
          highlight={{ lines: true, points: true }}
          tooltipContext={{ mode: "bisect-x" }}
          tooltip={tip}
          marks={chartMarks}
          padding={{ top: 8, bottom: 24, left: PLOT_SIDE, right: PLOT_SIDE }}
        />
      </div>
    </div>
    <p class="unseen" aria-live="polite">{active ? pointText(active) : ""}</p>
  {/if}

  {#if drawn === "ready"}
    <Disclosure label={words.table} detail={String(points.length)}>
      <Table caption={label} captionHidden {columns} rows={points} rowKey={(point) => String(point.at.getTime())} cell={numberCell} density="compact" />
    </Disclosure>
  {/if}
</figure>

<style>
  .time-chart {
    display: grid;
    gap: var(--cl-space-2xs);
    min-inline-size: 0;
    margin: 0;
  }

  .label {
    font: var(--cl-type-label);
  }

  /* What the chart says, in a sentence: read with the plot by screen readers. */
  .summary {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .unseen {
    position: absolute;
    inline-size: 1ch;
    block-size: 1ch;
    margin: 0;
    overflow: hidden;
    clip-path: inset(50%);
    white-space: nowrap;
  }

  /* The legend: each series' swatch and name, a toggle that hides and shows it. */
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 0 var(--cl-space-xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .key {
    display: inline-flex;
    align-items: center;
    gap: var(--cl-space-2xs);
    min-block-size: var(--cl-size-target);
    padding: 0 var(--cl-space-2xs);
    border: 0;
    border-radius: var(--cl-radius-m);
    background: none;
    color: var(--cl-color-fg-default);
    font: var(--cl-type-small);
    cursor: pointer;
    transition:
      background-color var(--cl-duration-fast) var(--cl-easing-standard),
      color var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .key:disabled {
    cursor: default;
  }

  .key:hover:enabled {
    background: var(--cl-color-bg-soft);
  }

  .key[aria-pressed="false"] {
    color: var(--cl-color-fg-muted);
    text-decoration: line-through;
  }

  .swatch {
    inline-size: var(--cl-space-s);
    block-size: var(--cl-line-thick);
    border-block-start: var(--cl-line-thick) solid var(--series);
  }

  /* A series' colour by its place: the four chart roles in turn, dashed from the fifth. */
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

  [data-dash] .swatch {
    border-block-start-style: dashed;
  }

  /* The plot: as tall as its size says, whatever it holds, so nothing moves when the points come.
     LayerChart's own colours are pointed at roles here; its parts are drawn in layerchart.css. */
  .plot {
    position: relative;
    block-size: var(--plot);
    min-inline-size: 0;
    border-radius: var(--cl-radius-m);

    --color-primary: var(--cl-color-chart-series-1);
    --color-surface-100: var(--cl-color-bg-surface);
    --color-surface-200: var(--cl-color-bg-soft);
    --color-surface-300: var(--cl-color-bg-page);
    --color-surface-content: var(--cl-color-fg-muted);
  }

  .drawing {
    block-size: 100%;
    animation: appear calc(var(--cl-duration-normal) * 2) var(--cl-easing-standard) both;
  }

  /* The tooltip floats over the plot: a surface, its edge and the overlay's shadow. */
  .tip {
    display: grid;
    gap: var(--cl-space-3xs);
    min-inline-size: 16ch;
    padding: var(--cl-space-2xs) var(--cl-space-xs);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-bg-surface);
    color: var(--cl-color-fg-default);
    box-shadow: var(--cl-elevation-overlay);
    font: var(--cl-type-small);
  }

  .when {
    margin: 0;
    font: var(--cl-type-label);
  }

  .values {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .value {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr) auto;
    gap: var(--cl-space-2xs);
    align-items: center;
  }

  .value .swatch {
    inline-size: var(--cl-space-xs);
  }

  .key[aria-pressed="false"] .swatch {
    opacity: var(--cl-opacity-disabled);
  }

  .number {
    font-variant-numeric: tabular-nums;
  }

  .plot[tabindex]:focus-visible {
    outline: var(--cl-focus-width) solid var(--cl-color-border-focus);
    outline-offset: var(--cl-focus-offset);
  }

  .message {
    display: grid;
    place-items: center;
    block-size: 100%;
    margin: 0;
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) dashed var(--cl-color-border-default);
    border-radius: var(--cl-radius-m);
    color: var(--cl-color-fg-muted);
    text-align: center;
  }

  .bone {
    display: block;
    block-size: 100%;
    border-radius: var(--cl-radius-m);
    background: linear-gradient(to right, var(--cl-color-bg-soft) 30%, var(--cl-color-bg-surface) 50%, var(--cl-color-bg-soft) 70%);
    background-size: 300% 100%;
    animation: shimmer calc(var(--cl-duration-normal) * 8) linear infinite;
  }

  .time-chart[data-state="ready"] .plot {
    cursor: crosshair;
  }

  .time-chart[data-state="loading"] .plot {
    cursor: progress;
  }

  .time-chart[data-state="empty"] .plot {
    cursor: default;
  }

  .time-chart[data-size="compact"] {
    --plot: var(--cl-size-chart-compact);
  }

  .time-chart[data-size="standard"] {
    --plot: var(--cl-size-chart);
  }

  .time-chart[data-size="tall"] {
    --plot: var(--cl-size-chart-tall);
  }

  /* From nothing to the drawing as it is. */
  @keyframes appear {
    from {
      opacity: 0;
    }
  }

  @keyframes shimmer {
    from {
      background-position: 100% 0;
    }

    to {
      background-position: 0 0;
    }
  }
</style>
