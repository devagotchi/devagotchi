<!-- DeployStep: one step of a run, as the engine's StepView says it stands: whose it is, its state, what it runs and what that printed, the operator's command and links, the answers the AI repeated back, the secret it asks for by its name in their vault (the field on this computer's page), and the buttons the engine says the step takes now. Draws only. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  import type { Act, Link, RunView, StepView } from "../../api/generated/deploy.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Disclosure from "#coldlight/primitives/Disclosure/Disclosure.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import { content as t } from "./content.ts";
  import SecretField from "./SecretField.svelte";
  import { answersOf, printed, stepTone, tail } from "./state.ts";

  interface Props {
    step: StepView;
    run: RunView;
    busy?: Act;
    onact?: (action: Act) => void;
    link: Snippet<[Link]>;
    /** Where it is drawn: only this computer's page takes a secret. */
    place?: "chat" | "page";
    /** The secret being saved, by reference. */
    saving?: string;
    onsave?: (reference: string, value: string) => void;
  }

  let { step, run, busy, onact, link, place = "page", saving, onsave }: Props = $props();

  const answers = $derived(answersOf(run, step));
  const live = $derived(step.state === "running" || step.state === "failed");
  const labels: Partial<Record<Act, string>> = {
    retry: t.failed.retry,
    skip: t.yours.skip,
    change: t.answers.change,
  };
  function label(action: Act): string {
    if (action === "confirm") return step.asks ? t.answers.confirm : t.yours.done;
    if (action === "run") return step.state === "awaiting_approval" ? t.run.shown : step.state === "checking" ? t.run.check : t.run.next;
    return labels[action] ?? action;
  }
  // The step's main act, the one the operator is waited on for, stands out; the others are quieter.
  const main = (action: Act) => action === "confirm" || action === "retry" || (action === "run" && step.state !== "next");
</script>

{#snippet detail()}
  {#if step.what}<p class="what">{step.what}</p>{/if}
  {#if step.preview.length > 0}
    <section class="commands" aria-label={t.preview}>
      <p class="label">{t.preview}</p>
      {#each step.preview as line, n (n)}
        <Code code={line} language="shell" />
      {/each}
    </section>
  {/if}

  {#if step.upload && step.state !== "skipped"}
    <Disclosure label={t.upload.title(step.upload.folder)} detail={t.upload.count(step.upload.files.length)}>
      <ul class="sums">
        {#each step.upload.files as file (file.name)}
          <li><span class="name">{file.name}</span> <Code code={file.sha256} display="inline" language="sha256" /></li>
        {/each}
      </ul>
    </Disclosure>
  {/if}

  {#if step.operator_runs}
    <p class="label">{t.yours.runIt}</p>
    <Code code={step.operator_runs} language="shell" copyLabel={t.yours.copy} copiedLabel={t.yours.copied} copyFailedLabel={t.yours.copyFailed} />
  {/if}
  {#if step.links.length > 0 || step.paste_on}
    <ul class="links">
      {#each step.links as item (item.label)}
        <li>{@render link(item)}</li>
      {/each}
      {#if step.paste_on && !step.links.some((item) => item.purpose === "paste")}
        <li>{@render link(step.paste_on)}</li>
      {/if}
    </ul>
  {:else if step.no_link && step.kind === "operator"}
    <p class="quiet">{step.no_link}</p>
  {/if}
  {#if step.checked && step.acts.includes("confirm") && !step.asks}<p class="quiet">{t.yours.checked}</p>{/if}
{/snippet}

<article class="step" data-step={step.id} data-state={step.state} aria-labelledby={`step-${step.id}`}>
  <header>
    <h3 id={`step-${step.id}`}>{step.title}</h3>
    <div class="marks">
      <Badge tone={stepTone(step.state)}>{t.step[step.state]}</Badge>
      <Badge tone={step.kind === "operator" ? "accent" : "neutral"}>{t.kind[step.kind]}</Badge>
    </div>
  </header>

  {#if step.only_when}<p class="quiet">{t.onlyWhen(step.only_when)}</p>{/if}
  {#if step.optional}<p class="quiet">{t.optional}</p>{/if}
  {#if step.note}<p class="note">{step.note}</p>{/if}

  {#if step.asks && step.state === "awaiting_operator"}
    {#if answers.length > 0}
      <section class="answers" aria-label={t.answers.title}>
        <h4>{t.answers.title}</h4>
        <dl>
          {#each answers as answer (answer.id)}
            <div class="answer"><dt>{answer.prompt}</dt><dd>{answer.value}</dd></div>
          {/each}
        </dl>
      </section>
    {:else}
      <p class="quiet">{t.answers.empty}</p>
    {/if}
  {/if}

  {#if step.secret && (step.state === "awaiting_operator" || (step.state === "done" && run.state === "failed"))}
    <SecretField ask={step.secret} {place} busy={saving === step.secret.reference} {onsave} />
  {:else if step.secret && step.state === "done"}
    <p class="quiet">{t.secret.kept(step.secret.reference)}</p>
  {/if}

  {#if step.state === "awaiting_approval"}
    <Notice tone="warning" title={t.approve.title}>{t.approve.body}</Notice>
  {/if}

  {#if step.commands.length > 0 && step.state !== "done" && step.state !== "skipped"}
    <section class="commands" aria-label={t.commands.title}>
      {#each step.commands as command, n (n)}
        <div class="command" data-state={command.state}>
          <p class="label">{command.label}</p>
          <Code code={command.shown} language="shell" />
          {#if live && printed(command)}
            <Code code={tail(command.output, 14)} language="output" />
          {/if}
        </div>
      {/each}
    </section>
  {:else if step.commands.some(printed)}
    <Disclosure label={t.commands.output} detail={t.commands.count(step.commands.length)}>
      {#each step.commands as command, n (n)}
        <p class="label">{command.label}{command.exit_code !== undefined && command.exit_code !== null ? ` (${t.commands.exit(command.exit_code)})` : ""}</p>
        <Code code={command.shown} language="shell" />
        {#if printed(command)}<Code code={command.output} language="output" />{/if}
        {#if command.cut}<p class="quiet">{t.commands.cut}</p>{/if}
      {/each}
    </Disclosure>
  {/if}

  {#if step.state === "waiting"}
    <Disclosure label={t.later} detail={step.preview.length > 0 ? t.commands.count(step.preview.length) : t.kind[step.kind]}>
      {@render detail()}
    </Disclosure>
  {:else if step.state !== "done" && step.state !== "skipped"}
    {@render detail()}
  {/if}

  {#if step.acts.length > 0}
    <div class="buttons">
      {#each step.acts as action (action)}
        <Button
          tone={main(action) ? "accent" : "neutral"}
          emphasis={main(action) ? "solid" : "outline"}
          busy={busy === action}
          onclick={() => onact?.(action)}
        >
          {label(action)}
        </Button>
      {/each}
    </div>
  {/if}
</article>

<style>
  .step {
    display: flex;
    flex-direction: column;
    gap: var(--cl-space-xs);
    padding-block-end: var(--cl-space-s);
  }

  header {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: baseline;
    justify-content: space-between;
  }

  h3 {
    margin: 0;
    font: var(--cl-type-title);
  }

  h4 {
    margin: 0;
    font: var(--cl-type-label);
  }

  .marks,
  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-2xs);
  }

  .what,
  .note {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .note {
    color: var(--cl-color-fg-muted);
  }

  .quiet,
  .label {
    margin: 0;
    overflow-wrap: anywhere;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .commands,
  .command {
    display: flex;
    flex-direction: column;
    gap: var(--cl-space-2xs);
    min-inline-size: 0;
  }

  .answers dl {
    display: grid;
    gap: var(--cl-space-2xs);
    margin: 0;
  }

  .answer {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  dt {
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  dd {
    margin: 0;
    font: var(--cl-type-label);
    overflow-wrap: anywhere;
  }

  .sums {
    display: flex;
    flex-direction: column;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    list-style: none;
    font: var(--cl-type-small);
  }

  .name {
    font: var(--cl-type-label);
  }

  .links {
    display: flex;
    flex-direction: column;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }
</style>
