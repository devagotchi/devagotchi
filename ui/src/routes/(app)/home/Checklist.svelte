<!-- Checklist: the steps of getting started, each ticked from what the hub answered (connected an AI, added a machine, ran a command, told on a phone where the hub notifies, called a service), with the one to do next lifted and its action ready. -->
<script lang="ts">
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Meter from "#coldlight/primitives/Meter/Meter.svelte";
  import { content } from "./content.ts";
  import type { Steps } from "./state.ts";

  interface Props {
    steps: Steps;
    /** Opens the guide that connects an AI. */
    onconnect?: () => void;
    /** Opens the first things to ask. */
    onasks?: () => void;
    /** Goes to one of the hub's pages (adding a machine, connections). */
    onpage?: (path: string) => void;
  }

  let { steps, onconnect, onasks, onpage }: Props = $props();

  const t = content.start;
  const every = ["connect", "machine", "run", "phone", "service"] as const;
  // The steps this hub offers: being told on a phone only where it notifies.
  const order = $derived(every.filter((step) => steps[step] !== undefined));
  const done = $derived(order.filter((step) => steps[step]).length);
  // The step to do next: the first not done, the optional one last.
  const next = $derived(order.find((step) => !steps[step]));

  function act(step: (typeof every)[number]) {
    if (step === "connect") onconnect?.();
    else if (step === "machine") onpage?.(content.paths.addMachine);
    else if (step === "run") onasks?.();
    else if (step === "phone") onpage?.(content.paths.notify);
    else onpage?.(content.paths.connections);
  }
</script>

<Card title={t.title} description={t.description} emphasis="raised">
  <div class="progress">
    <Meter label={t.title} value={done} max={order.length} valueText={t.progress(done, order.length)} />
  </div>
  <ol class="steps">
    {#each order as step, index (step)}
      {@const words = t.steps[step]}
      <li class="step" class:done={steps[step]} class:next={next === step} data-step={step}>
        <span class="mark" aria-hidden="true">{steps[step] ? "✓" : index + 1}</span>
        <div class="words">
          <strong>{words.title}</strong>
          <span class="body">{steps[step] ? t.done : words.body}</span>
        </div>
        {#if !steps[step]}
          <span class="act"><Button tone={next === step ? "accent" : "neutral"} onclick={() => act(step)}>{words.action}</Button></span>
        {/if}
      </li>
    {/each}
  </ol>
</Card>

<style>
  .progress {
    margin-block-end: var(--cl-space-s);
  }

  .steps {
    display: grid;
    gap: var(--cl-space-2xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* The mark, the words, then the action, on one line while the words keep room to read (16ch);
     narrower, as on a phone or in a wider font, the action wraps under them to the line's end and
     never squeezes them or is drawn over them (ui.md Q16), as AsksList does. No breakpoint: the
     line decides. */
  .step {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-s);
    align-items: center;
    padding: var(--cl-space-xs) var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-bg-surface);
    transition:
      background var(--cl-duration-normal) var(--cl-easing-standard),
      border-color var(--cl-duration-normal) var(--cl-easing-standard);
  }

  .step.next {
    border-color: var(--cl-color-accent-fg);
    background: var(--cl-color-accent-subtle);
  }

  .step.done {
    background: var(--cl-color-bg-soft);
  }

  .mark {
    display: grid;
    flex: none;
    place-items: center;
    inline-size: var(--cl-space-l);
    block-size: var(--cl-space-l);
    border-radius: var(--cl-radius-pill);
    border: var(--cl-line-thick) solid var(--cl-color-border-default);
    font-weight: var(--cl-weight-bold);
  }

  .next .mark {
    border-color: var(--cl-color-accent-fg);
    color: var(--cl-color-accent-fg);
  }

  .done .mark {
    border-color: var(--cl-color-success-fg);
    background: var(--cl-color-success-fg);
    color: var(--cl-color-bg-page);
  }

  .words {
    display: grid;
    flex: 999 1 16ch;
    gap: var(--cl-space-3xs);
    min-inline-size: 0;
    overflow-wrap: break-word;
  }

  .act {
    margin-inline-start: auto;
  }

  .body {
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .done strong {
    color: var(--cl-color-fg-muted);
  }

  @media (prefers-reduced-motion: reduce) {
    .step {
      transition: none;
    }
  }
</style>
