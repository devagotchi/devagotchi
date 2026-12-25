<!-- RoutePanel: the panel of one end of routes on a RouteMap, beside the map: its name, every route it could have as a checkbox (what a line does, by keyboard), and the screen's own settings for it. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import { arrive } from "../../motion/physics.ts";
  import Button from "../../primitives/Button/Button.svelte";

  interface Props {
    title: string;
    detail: string;
    /** Over the checkboxes: "Can reach" or "Reached by". */
    legend: string;
    others: ReadonlyArray<{ id: string; title: string }>;
    joined: ReadonlySet<string>;
    nothing: string;
    close: string;
    ontoggle: (id: string, on: boolean) => void;
    onclose: () => void;
    details?: Snippet;
  }

  let { title, detail, legend, others, joined, nothing, close, ontoggle, onclose, details }: Props = $props();
</script>

<section class="panel" aria-label={title} {@attach arrive()}>
  <header class="head">
    <div class="named">
      <strong class="title">{title}</strong>
      <span class="detail">{detail}</span>
    </div>
    <Button emphasis="quiet" onclick={onclose}>{close}</Button>
  </header>
  <fieldset class="choices">
    <legend class="legend">{legend}</legend>
    {#each others as other (other.id)}
      <label class="choice">
        <input type="checkbox" checked={joined.has(other.id)} onchange={(event) => ontoggle(other.id, event.currentTarget.checked)} />
        <span>{other.title}</span>
      </label>
    {:else}
      <p class="nothing">{nothing}</p>
    {/each}
  </fieldset>
  {#if details}
    <div class="details">{@render details()}</div>
  {/if}
</section>

<style>
  /* It stands beside the map, so it is a raised surface, not glass (glass is for what floats,
     ui.md U18). */
  .panel {
    display: grid;
    align-content: start;
    gap: var(--cl-space-xs);
    min-inline-size: calc(var(--cl-space-3xl) * 3.5);
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
    box-shadow: var(--cl-elevation-raised);
    color: var(--cl-color-fg-default);
  }

  .head {
    display: flex;
    gap: var(--cl-space-xs);
    align-items: start;
    justify-content: space-between;
  }

  .named {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .title {
    font: var(--cl-type-title);
  }

  .detail,
  .nothing {
    margin: 0;
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .choices {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    border: none;
  }

  .legend {
    margin-block-end: var(--cl-space-2xs);
    padding: 0;
    font: var(--cl-type-label);
  }

  .choice {
    display: flex;
    gap: var(--cl-space-2xs);
    align-items: center;
    min-block-size: var(--cl-size-target);
    font: var(--cl-type-body);
    cursor: pointer;
  }

  .choice input {
    inline-size: var(--cl-step-0);
    block-size: var(--cl-step-0);
    accent-color: var(--cl-color-action-fill);
  }

  .details {
    padding-block-start: var(--cl-space-xs);
    border-block-start: var(--cl-line-thin) solid var(--cl-color-border-default);
  }
</style>
