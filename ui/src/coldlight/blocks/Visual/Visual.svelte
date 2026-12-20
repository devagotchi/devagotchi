<!-- Visual: one of Devagotchi's flat vector 2.0 illustrations (references.md beside it): the hub, a machine, an AI app, the phone, a connection, or nothing yet, drawn in the theme's colours with a spark of life. Its variants are in Visual.variants.ts. -->
<script lang="ts">
  import type { HTMLAttributes } from "svelte/elements";
  import { meta, type VisualKind, type VisualSize } from "./Visual.variants.ts";

  interface Props extends Omit<HTMLAttributes<HTMLElement>, "children"> {
    kind: VisualKind;
    size?: VisualSize;
    /** What it shows, when it says something the words around it do not. Without it, it is decoration. */
    label?: string;
  }

  let { kind, size = meta.variants.size.default, label, ...rest }: Props = $props();
</script>

<span {...rest} class="visual" data-kind={kind} data-size={size}>
  <svg viewBox="0 0 120 96" role={label ? "img" : undefined} aria-label={label} aria-hidden={label ? undefined : "true"}>
    <ellipse class="soft" cx="62" cy="52" rx="50" ry="38" />
    {#if kind === "hub"}
      <rect class="deep" x="41" y="21" width="42" height="62" rx="9" />
      <rect class="body" x="38" y="18" width="42" height="62" rx="9" />
      <rect class="surface" x="45" y="28" width="28" height="7" rx="3.5" />
      <rect class="surface" x="45" y="40" width="28" height="7" rx="3.5" />
      <rect class="surface" x="45" y="52" width="28" height="7" rx="3.5" />
      <circle class="spark" cx="49" cy="31.5" r="2" />
      <circle class="glow" cx="49" cy="43.5" r="2" />
      <circle class="spark" cx="49" cy="55.5" r="2" />
      <path class="arc spark-line" d="M86 30 a12 12 0 0 1 0 18" />
      <path class="arc spark-line" d="M92 25 a19 19 0 0 1 0 28" />
      <circle class="glow twinkle" cx="28" cy="26" r="3" />
    {:else if kind === "machine"}
      <rect class="deep" x="27" y="23" width="66" height="44" rx="7" />
      <rect class="body" x="24" y="20" width="66" height="44" rx="7" />
      <rect class="surface" x="30" y="26" width="54" height="32" rx="4" />
      <rect class="spark" x="35" y="32" width="22" height="4" rx="2" />
      <rect class="glow" x="35" y="40" width="34" height="4" rx="2" />
      <rect class="line" x="35" y="48" width="16" height="4" rx="2" />
      <rect class="deep" x="17" y="68" width="82" height="9" rx="4.5" />
      <rect class="body" x="14" y="65" width="82" height="9" rx="4.5" />
      <circle class="spark twinkle" cx="100" cy="22" r="3" />
    {:else if kind === "ai"}
      <rect class="deep" x="29" y="23" width="62" height="44" rx="14" />
      <rect class="body" x="26" y="20" width="62" height="44" rx="14" />
      <path class="body" d="M40 60 l-6 16 l18 -12 z" />
      <circle class="surface" cx="44" cy="42" r="4.5" />
      <circle class="surface" cx="57" cy="42" r="4.5" />
      <circle class="surface" cx="70" cy="42" r="4.5" />
      <path class="glow twinkle" d="M96 16 l3 7 l7 3 l-7 3 l-3 7 l-3 -7 l-7 -3 l7 -3 z" />
      <circle class="spark twinkle" cx="20" cy="70" r="3" />
    {:else if kind === "phone"}
      <rect class="deep" x="43" y="14" width="38" height="70" rx="9" />
      <rect class="ink" x="40" y="11" width="38" height="70" rx="9" />
      <rect class="surface" x="44" y="18" width="30" height="56" rx="5" />
      <rect class="body" x="47" y="26" width="24" height="16" rx="4" />
      <path class="check" d="M53 34 l3 3 l6 -6" />
      <rect class="line" x="47" y="47" width="24" height="4" rx="2" />
      <rect class="line" x="47" y="55" width="16" height="4" rx="2" />
      <circle class="glow twinkle" cx="88" cy="24" r="3.5" />
      <circle class="spark twinkle" cx="30" cy="60" r="3" />
    {:else if kind === "person"}
      <circle class="deep" cx="63" cy="35" r="15" />
      <circle class="body" cx="60" cy="32" r="15" />
      <path class="deep" d="M33 84 a30 26 0 0 1 60 0 z" />
      <path class="body" d="M30 81 a30 26 0 0 1 60 0 z" />
      <circle class="glow twinkle" cx="92" cy="22" r="3" />
      <circle class="spark twinkle" cx="26" cy="30" r="2.5" />
    {:else if kind === "connect"}
      <path class="link" d="M36 48 H84" />
      <rect class="deep" x="17" y="35" width="28" height="28" rx="8" />
      <rect class="body" x="14" y="32" width="28" height="28" rx="8" />
      <rect class="deep" x="81" y="35" width="28" height="28" rx="8" />
      <rect class="spark" x="78" y="32" width="28" height="28" rx="8" />
      <circle class="glow" cx="60" cy="46" r="7" />
      <circle class="surface" cx="60" cy="46" r="3" />
      <circle class="spark twinkle" cx="60" cy="22" r="2.5" />
    {:else}
      <path class="deep" d="M31 45 L63 36 L94 45 L94 74 L63 84 L31 74 Z" />
      <path class="body" d="M28 42 L60 33 L91 42 L91 71 L60 81 L28 71 Z" />
      <path class="surface" d="M28 42 L60 51 L91 42 L60 33 Z" />
      <path class="line" d="M60 51 L60 81" />
      <circle class="glow twinkle" cx="60" cy="22" r="4" />
      <circle class="spark twinkle" cx="40" cy="24" r="2.5" />
      <circle class="spark twinkle" cx="82" cy="26" r="2.5" />
    {/if}
  </svg>
</span>

<style>
  .visual {
    display: inline-block;
    line-height: 0;
  }

  .visual[data-size="small"] svg {
    inline-size: var(--cl-space-2xl);
  }

  .visual[data-size="medium"] svg {
    inline-size: var(--cl-space-3xl);
  }

  .visual[data-size="large"] svg {
    inline-size: calc(var(--cl-space-3xl) * 2);
  }

  .visual[data-kind="hub"],
  .visual[data-kind="machine"],
  .visual[data-kind="ai"],
  .visual[data-kind="phone"],
  .visual[data-kind="person"],
  .visual[data-kind="connect"],
  .visual[data-kind="empty"] {
    vertical-align: middle;
  }

  .soft {
    fill: var(--cl-color-accent-subtle);
  }

  .body {
    fill: var(--cl-color-accent-fg);
  }

  .deep {
    fill: var(--cl-color-accent-fg-lit);
  }

  .surface {
    fill: var(--cl-color-bg-surface);
  }

  .line {
    fill: var(--cl-color-border-default);
    stroke: var(--cl-color-border-default);
  }

  .ink {
    fill: var(--cl-color-fg-default);
  }

  .spark {
    fill: var(--cl-color-effect-spark);
  }

  .glow {
    fill: var(--cl-color-effect-glow);
  }

  .spark-line,
  .check,
  .link {
    fill: none;
    stroke-linecap: round;
    stroke-width: var(--cl-line-thick);
  }

  .spark-line {
    stroke: var(--cl-color-effect-spark);
  }

  .check {
    stroke: var(--cl-color-bg-surface);
  }

  .link {
    stroke: var(--cl-color-accent-fg);
    stroke-dasharray: 4 6;
    animation: flow calc(var(--cl-duration-normal) * 6) linear infinite;
  }

  .twinkle {
    animation: twinkle calc(var(--cl-duration-normal) * 9) var(--cl-easing-standard) infinite alternate;
  }

  @keyframes twinkle {
    to {
      opacity: var(--cl-opacity-disabled);
    }
  }

  @keyframes flow {
    to {
      stroke-dashoffset: -20;
    }
  }
</style>
