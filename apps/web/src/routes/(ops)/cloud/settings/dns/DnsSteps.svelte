<!-- DnsSteps: the fix's steps in the hub's words, in the order it took them, filling in while it runs (finding the domain at the provider, reading each address, each change, its entry in the audit log, each address left as it was, reading again), each marked done, failed or left; while it runs, the next step is shown as being worked on. A polite live log, so a screen reader hears each step as it comes. Draws only. -->
<script lang="ts">
  import type { DnsOutcome, DnsStep } from "../../../../../api/generated/dns.ts";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Timeline from "#coldlight/primitives/Timeline/Timeline.svelte";
  import type { TimelineTone } from "#coldlight/primitives/Timeline/Timeline.variants.ts";
  import { dns as t } from "./content.ts";

  interface Props {
    steps: DnsStep[];
    /** The fix is still running: more steps are coming. */
    running: boolean;
  }

  let { steps, running }: Props = $props();

  interface Line {
    key: string;
    tone: TimelineTone;
    label: string;
    words: string;
    host: string | null;
  }

  const tones: Record<DnsOutcome, TimelineTone> = { done: "success", failed: "danger", skipped: "warning" };

  const lines = $derived.by((): Line[] => {
    const taken = steps.map((step, index) => ({
      key: String(index),
      tone: tones[step.outcome],
      label: t.steps.kinds[step.kind],
      words: step.words,
      host: step.host,
    }));
    return running ? [...taken, { key: "next", tone: "pending", label: "", words: t.steps.working, host: null }] : taken;
  });
</script>

<Card title={running ? t.steps.running : t.steps.done}>
  <div class="log" role="log" aria-busy={running}>
    <Timeline items={lines} key={(line) => line.key} label={t.steps.label} tone={(line) => line.tone}>
      {#snippet item(line)}
        <p class="step" data-tone={line.tone} data-host={line.host ?? ""}>
          {#if line.label}<span class="kind">{line.label}</span>{/if}
          <span class="words">{line.words}</span>
        </p>
      {/snippet}
    </Timeline>
  </div>
</Card>

<style>
  .step {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    overflow-wrap: anywhere;
  }

  .kind {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .step[data-tone="pending"] .words {
    color: var(--cl-color-fg-muted);
  }
</style>
