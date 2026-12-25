<!-- DeployView: a server's setup, live, as the engine's RunView says it stands. The AI driving it and when it last acted; what happens next and whose turn it is; the claim link the moment the install prints it; every step in order with what it runs, what it printed (secrets taken out), its links and the operator's buttons; everything that happened; the run's record. Draws only: DeployPage reads and acts through src/api/deploy.ts, in a chat's frame or on this computer's page. -->
<script lang="ts">
  import { ExternalLink, Pause, Play, Square } from "@lucide/svelte";
  import type { Act, Link, StepView } from "../../api/generated/deploy.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Disclosure from "#coldlight/primitives/Disclosure/Disclosure.svelte";
  import Heartbeat from "#coldlight/primitives/Heartbeat/Heartbeat.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Pulse from "#coldlight/primitives/Pulse/Pulse.svelte";
  import Timeline from "#coldlight/primitives/Timeline/Timeline.svelte";
  import { content as t } from "./content.ts";
  import { runTone, secondsSince, heard, stepTone, type DeployState, type Refused } from "./state.ts";
  import DeployStep from "./DeployStep.svelte";
  import SecretField from "./SecretField.svelte";

  interface Props {
    view: DeployState;
    /** Now, in milliseconds: the page's clock, for "last step 12 s ago". */
    now: number;
    /** The act being sent, while it goes. */
    busy?: Act;
    /** The engine's refusal of the last act. */
    refused?: Refused;
    /** Where it is drawn: a chat's frame, or its own page (which can open the record). */
    place?: "chat" | "page";
    onact?: (action: Act, step?: string) => void;
    /** Open a link for the person (in a chat, the chat opens it once they confirm). */
    onopen?: (url: string) => void;
    /** The secret being saved, by reference. */
    saving?: string;
    /** Save a secret the run asks for, by reference: on this computer's page only. */
    onsave?: (reference: string, value: string) => void;
  }

  let { view, now, busy, refused, place = "page", onact, onopen, saving, onsave }: Props = $props();

  let stopping = $state(false);

  const run = $derived(view.kind === "ready" ? view.run : undefined);
  const failed = $derived(run?.steps.find((step) => step.state === "failed" && step.acts.includes("retry")));
  const driverName = $derived(run ? (run.driver.client_title ?? run.driver.client) : "");

  function open(event: MouseEvent, url: string) {
    if (!onopen) return;
    event.preventDefault();
    onopen(url);
  }

  function act(action: Act, step?: StepView) {
    onact?.(action, step?.id);
  }

  function stop() {
    stopping = false;
    onact?.("stop");
  }
</script>

{#snippet link(item: Link)}
  {#if item.url}
    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a vendor's page or the hub being set up, from the engine's run; this view is outside the app -->
    <a class="link" data-purpose={item.purpose} href={item.url} target="_blank" rel="noopener noreferrer" onclick={(event) => open(event, item.url ?? "")}>
      <span class="purpose">{t.purpose[item.purpose]}</span>
      <span>{item.label}</span>
      <ExternalLink size={16} aria-hidden="true" />
    </a>
  {:else if item.instead}
    <p class="instead" data-purpose={item.purpose}><span class="purpose">{t.purpose[item.purpose]}</span> {item.label}: {item.instead}</p>
  {:else}
    <p class="unavailable" data-purpose={item.purpose}><span class="purpose">{t.purpose[item.purpose]}</span> {item.label}: {t.unavailable(item.unavailable ?? "")}</p>
  {/if}
{/snippet}

<PageShell title={t.title} summary={t.summary} width="full">
  {#snippet status()}
    {#if run}
      <Badge tone={runTone(run.state)}>{t.state[run.state]}</Badge>
      {#if view.kind === "ready"}<Pulse label={view.live ? t.live : t.reconnecting} tone={view.live ? "live" : "pending"} />{/if}
    {/if}
  {/snippet}
  {#snippet action()}
    {#if run?.acts.includes("pause")}
      <Button icon={Pause} busy={busy === "pause"} onclick={() => act("pause")}>{t.controls.pause}</Button>
    {:else if run?.acts.includes("resume")}
      <Button tone="accent" emphasis="solid" icon={Play} busy={busy === "resume"} onclick={() => act("resume")}>{t.controls.resume}</Button>
    {/if}
  {/snippet}

  {#if view.kind === "loading"}
    <p class="quiet" role="status">{t.loading}</p>
  {:else if view.kind === "waiting"}
    <p class="quiet" role="status">{t.waitingForChat}</p>
  {:else if view.kind === "lost"}
    <Notice tone="danger" title={t.lost}>{view.message} {t.lostNext}</Notice>
  {:else if run}
    <div class="run">
      <Card title={t.driver.title} headingLevel={2}>
        <div class="driver">
          <Heartbeat
            who={driverName}
            state={heard(run, now)}
            detail={run.driver.seen_at ? t.driver.seen(t.ago(secondsSince(run.driver.seen_at, now))) : t.driver.never}
          />
          <p class="quiet">
            {run.driver.model ? t.driver.model(run.driver.model) : t.driver.noModel}{run.driver.client_version ? `, ${t.driver.version(run.driver.client_version)}` : ""}
          </p>
          <p class="quiet">{run.driver.renders_views ? t.driver.views : t.driver.noViews}</p>
        </div>
      </Card>

      {#if run.claim_url}
        <section class="claim" aria-labelledby="claim-title" data-surface="raised">
          <h2 id="claim-title">{t.claim.title}</h2>
          <p>{t.claim.body}</p>
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the operator's claim link, as the install printed it -->
          <a class="go" data-surface="brand" href={run.claim_url} target="_blank" rel="noopener noreferrer" onclick={(event) => open(event, run.claim_url ?? "")}>
            {t.claim.open}
            <ExternalLink size={20} aria-hidden="true" />
          </a>
        </section>
      {/if}

      {#if run.acts.includes("approve_plan")}
        <section class="approve" aria-labelledby="plan-title" data-surface="raised">
          <h2 id="plan-title">{t.plan.title}</h2>
          <p>{t.plan.body}</p>
          <Button tone="accent" emphasis="solid" busy={busy === "approve_plan"} onclick={() => act("approve_plan")}>{t.plan.button}</Button>
        </section>
      {/if}

      {#if refused}
        <Notice tone="danger" title={t.refused} live><span class="words">{refused.message} {refused.next}</span></Notice>
      {/if}

      {#if failed}
        <Notice tone="danger" title={`${t.failed.title}: ${failed.title}`} live>
          <span class="words">{failed.reason}</span>
          {#snippet next()}
            <p class="next">{failed.next}</p>
            <div class="buttons">
              <Button tone="accent" emphasis="solid" busy={busy === "retry"} onclick={() => act("retry", failed)}>{t.failed.retry}</Button>
              <Button tone="danger" onclick={() => (stopping = true)}>{t.failed.stop}</Button>
            </div>
          {/snippet}
        </Notice>
      {:else if !run.acts.includes("approve_plan")}
        <Notice tone={run.turn === "operator" ? "warning" : run.state === "finished" ? "success" : "info"} title={t.turn[run.turn]}>{run.next}</Notice>
      {/if}

      {#if run.secrets.length > 0}
        <section class="asked" aria-labelledby="asked-title" data-surface="raised">
          <h2 id="asked-title">{t.secret.asked}</h2>
          {#each run.secrets as ask (ask.reference)}
            <SecretField {ask} {place} busy={saving === ask.reference} {onsave} />
          {/each}
        </section>
      {/if}

      <section aria-labelledby="steps-title">
        <h2 id="steps-title">{t.steps.title}</h2>
        <Timeline items={run.steps} key={(step) => step.id} label={t.steps.label} tone={(step) => stepTone(step.state)}>
          {#snippet item(step)}
            <DeployStep {step} {run} {busy} onact={(action) => act(action, step)} {link} {place} {saving} {onsave} />
          {/snippet}
        </Timeline>
      </section>

      <Disclosure label={t.activity.title} detail={t.activity.count(run.events.length)} surface="edged">
        <ol class="activity">
          {#each [...run.events].reverse() as event (event.seq)}
            <li><span class="actor" data-actor={event.actor}>{t.actor[event.actor]}</span> {event.words}</li>
          {/each}
        </ol>
      </Disclosure>

      <footer class="foot">
        <p class="quiet">{t.record.body(run.record)}</p>
        {#if place === "page"}
          <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the run's record on this page's own address, outside the app -->
          <a class="link" href={`/deploy/${run.run}/record`} target="_blank" rel="noopener noreferrer">{t.record.open}</a>
        {/if}
        <p class="quiet">{t.source(run.plan_source)}</p>
        {#if run.ssh_config}<p class="quiet">{t.sshConfig(run.ssh_config)}</p>{/if}
        {#if run.acts.includes("stop")}
          <Button tone="danger" icon={Square} onclick={() => (stopping = true)}>{t.controls.stop}</Button>
        {/if}
      </footer>
    </div>
  {/if}
</PageShell>

<Dialog bind:open={stopping} title={t.stop.title} description={t.stop.body} closeLabel={t.stop.close} tone="danger">
  <p>{t.stop.body}</p>
  {#snippet actions()}
    <Button onclick={() => (stopping = false)}>{t.stop.no}</Button>
    <Button tone="danger" emphasis="solid" busy={busy === "stop"} onclick={stop}>{t.stop.yes}</Button>
  {/snippet}
</Dialog>

<style>
  .run {
    display: flex;
    flex-direction: column;
    gap: var(--cl-space-m);
  }

  h2 {
    margin: 0 0 var(--cl-space-xs);
    font: var(--cl-type-heading);
  }

  .quiet {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
    overflow-wrap: anywhere;
  }

  .driver {
    display: flex;
    flex-direction: column;
    gap: var(--cl-space-3xs);
  }

  .approve,
  .asked {
    display: flex;
    flex-direction: column;
    gap: var(--cl-space-xs);
    align-items: start;
    padding: var(--cl-space-m);
    border-radius: var(--cl-radius-l);
  }

  .approve p {
    margin: 0;
  }

  .claim {
    display: flex;
    flex-direction: column;
    gap: var(--cl-space-xs);
    padding: var(--cl-space-m);
    border-radius: var(--cl-radius-l);
  }

  .claim p {
    margin: 0;
  }

  .go {
    display: inline-flex;
    gap: var(--cl-space-xs);
    align-items: center;
    justify-content: center;
    align-self: start;
    min-block-size: var(--cl-size-target);
    padding-inline: var(--cl-space-l);
    border-radius: var(--cl-radius-pill);
    font: var(--cl-type-title);
    text-decoration: none;
  }

  .link {
    display: inline-flex;
    flex-wrap: wrap;
    overflow-wrap: anywhere;
    gap: var(--cl-space-2xs);
    align-items: center;
    min-block-size: var(--cl-size-target);
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
    text-decoration: none;
  }

  .link:hover {
    color: var(--cl-color-accent-fg-lit);
  }

  .go:focus-visible,
  .link:focus-visible {
    outline: var(--cl-line-thick) solid var(--cl-color-border-focus);
    outline-offset: var(--cl-space-3xs);
  }

  .purpose {
    color: var(--cl-color-fg-muted);
  }

  .instead {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .unavailable {
    margin: 0;
    overflow-wrap: anywhere;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .next {
    margin: 0 0 var(--cl-space-xs);
    overflow-wrap: anywhere;
  }

  /* A reason may hold a hash or a path with no place to break: it breaks anywhere. */
  .words {
    overflow-wrap: anywhere;
  }

  .buttons {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
  }

  .activity {
    display: flex;
    flex-direction: column;
    gap: var(--cl-space-2xs);
    margin: 0;
    padding: 0;
    list-style: none;
    font: var(--cl-type-small);
  }

  .actor {
    font: var(--cl-type-label);
  }

  .foot {
    display: flex;
    flex-direction: column;
    gap: var(--cl-space-xs);
    align-items: start;
  }
</style>
