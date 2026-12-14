<!-- Setup: what the service needs before customers can sign up, pay and use it, as a checklist read from the engine (tenancy_service_get): Google sign-in, email, who gets in, plans and prices, payments (where the edition has Billing), staff. Each step says whether it is ready; its button opens a guide (Google, email: the exact steps and the address to copy) or the tab where it is done. -->
<script lang="ts">
  import type { ServiceAnswer } from "../../../../../api/generated/tenancy.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Meter from "#coldlight/primitives/Meter/Meter.svelte";
  import { content } from "../../content.ts";

  interface Props {
    service: ServiceAnswer;
    /** Whether this edition has Billing (its own domain folder). */
    billing: boolean;
    /** Goes to one of the hub's pages. */
    onnext?: (path: string) => void;
  }

  let { service, billing, onnext }: Props = $props();

  const t = content.setup;
  type Step = { id: string; ready: boolean | null; optional?: boolean; open: () => void };

  let googleOpen = $state(false);
  let mailOpen = $state(false);

  const steps = $derived<Step[]>([
    { id: "google", ready: service.sign_in.some((provider) => provider.name === "google"), open: () => (googleOpen = true) },
    { id: "mail", ready: service.mail, open: () => (mailOpen = true) },
    { id: "signUp", ready: service.sign_up_chosen, open: () => onnext?.(`${content.paths.customers}#sign-up`) },
    { id: "plans", ready: service.plans_saved, open: () => onnext?.("/cloud/revenue/plans") },
    ...(billing ? [{ id: "payments", ready: null, open: () => onnext?.("/billing/providers") }] : []),
    { id: "staff", ready: service.staff > 0, optional: true, open: () => onnext?.(content.paths.staff) },
  ]);
  const counted = $derived(steps.filter((step) => step.ready !== null && !step.optional));
  const done = $derived(counted.filter((step) => step.ready).length);
  const words = (id: string) => t.items[id as keyof typeof t.items];
  const copy = { copyLabel: t.copy, copiedLabel: t.copied, copyFailedLabel: t.copyFailed };
</script>

<Card title={t.title} description={t.description} emphasis="raised">
  <div class="progress">
    <Meter label={t.title} value={done} max={Math.max(1, counted.length)} valueText={t.progress(done, counted.length)} />
  </div>
  <ol class="steps">
    {#each steps as step (step.id)}
      <li class="step" class:ready={step.ready === true} data-step={step.id}>
        <div class="words">
          <strong>{words(step.id).title}</strong>
          <span class="small">{words(step.id).body}</span>
        </div>
        {#if step.ready === true}
          <Badge tone="success">{t.ready}</Badge>
        {:else if step.optional}
          <Badge tone="neutral">{t.optional}</Badge>
        {:else if step.ready === false}
          <Badge tone="warning">{t.todo}</Badge>
        {/if}
        {#if service.can_change || step.ready !== true}
          <Button tone={step.ready === false ? "accent" : "neutral"} emphasis={step.ready === false ? "solid" : "outline"} onclick={step.open}
            >{words(step.id).action}</Button
          >
        {/if}
      </li>
    {/each}
  </ol>
</Card>

<Dialog bind:open={googleOpen} title={t.google.title} description={t.google.description} closeLabel={t.close}>
  <ol class="guide">
    {#each t.google.steps as line, index (index)}
      <li>{line}</li>
    {/each}
  </ol>
  <p class="label">{t.google.redirect}</p>
  <Code code={service.google_callback} {...copy} />
  {#snippet actions()}
    <!-- Google's own console, outside this app: no route to resolve. -->
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -->
    <a class="external" href="https://console.cloud.google.com/apis/credentials" target="_blank" rel="noopener noreferrer">{t.google.consoleLink}</a>
    <Button tone="accent" onclick={() => onnext?.("/admin#sign-in")}>{t.google.settings}</Button>
  {/snippet}
</Dialog>

<Dialog bind:open={mailOpen} title={t.mail.title} description={t.mail.description} closeLabel={t.close}>
  <ol class="guide">
    {#each t.mail.steps as line, index (index)}
      <li>{line}</li>
    {/each}
  </ol>
  {#snippet actions()}
    <Button emphasis="quiet" onclick={() => (mailOpen = false)}>{t.close}</Button>
    <Button tone="accent" onclick={() => onnext?.("/admin#mail")}>{t.mail.settings}</Button>
  {/snippet}
</Dialog>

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

  .step {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto auto;
    gap: var(--cl-space-s);
    align-items: center;
    padding: var(--cl-space-xs) var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-surface);
  }

  .step.ready {
    background: var(--cl-color-surface-sunk);
  }

  .words {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .small {
    font: var(--cl-type-small);
    color: var(--cl-color-text-muted);
  }

  .guide {
    display: grid;
    gap: var(--cl-space-2xs);
    margin: 0 0 var(--cl-space-s);
    padding-inline-start: var(--cl-space-m);
  }

  .label {
    margin: 0 0 var(--cl-space-2xs);
    font: var(--cl-type-label);
  }

  .external {
    align-self: center;
    color: var(--cl-color-accent);
  }
</style>
