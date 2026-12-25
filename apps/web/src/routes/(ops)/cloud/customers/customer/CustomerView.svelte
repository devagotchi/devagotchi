<!-- CustomerView: Cloud Admin › Customers › A customer (POA&M 51 and 77), named by the customer: who they are and how they sign in, their space's addresses and the invite they came by (WhoCard); their plan, how it came to be and what they hold against it (PlanCard); their machines and AI apps (HoldingsCard); the staff's notes (NotesCard); and what happened in their space. Staff who manage customers change the plan, suspend or resume the space, and send a welcome again to a customer they added who has not chosen a password; each refusal says why. Draws only: +page.svelte calls the engine. -->
<script lang="ts">
  import type { ApiError } from "../../../../../api/call.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Dialog from "#coldlight/primitives/Dialog/Dialog.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import Timeline from "#coldlight/primitives/Timeline/Timeline.svelte";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import { isPage } from "../../state.ts";
  import { content as t } from "./content.ts";
  import HoldingsCard from "./HoldingsCard.svelte";
  import NotesCard from "./NotesCard.svelte";
  import PlanCard from "./PlanCard.svelte";
  import { day, nameOf, toneOf, welcomeOffered, type CustomerChanges, type CustomerState } from "./state.ts";
  import WhoCard from "./WhoCard.svelte";

  interface Props extends CustomerChanges {
    view: CustomerState;
    /** The section's pages, as tabs. */
    nav?: PageNav;
    /** Reads the customer again. */
    onretry?: () => void;
    /** Goes to a page a refusal named as its `next`. */
    onnext?: (path: string) => void;
    /** Puts away a welcome just sent, its link shown. */
    ondone?: () => void;
  }

  let { view, nav, onretry, onnext, ondone, onplan, onsuspend, onresume, onwelcome, onnote, ondelete }: Props = $props();

  const shown = $derived(view.kind === "shown" ? view : undefined);
  const answer = $derived(shown?.answer);
  const name = $derived(answer ? nameOf(answer, t.username) : t.title);
  const suspendedAt = $derived(answer?.customer.suspended_at ?? undefined);

  let suspending = $state(false);
  let reason = $state("");
  let welcoming = $state(false);
  let days = $state("7");

  function suspend(event: SubmitEvent) {
    event.preventDefault();
    onsuspend?.(reason.trim());
    suspending = false;
    reason = "";
  }

  function welcome(event: SubmitEvent) {
    event.preventDefault();
    onwelcome?.(Number(days));
    welcoming = false;
  }

  function askWelcome() {
    days = String(answer?.welcome_days_default ?? 7);
    welcoming = true;
  }
</script>

{#snippet refusal(error: ApiError, title: string)}
  <Notice tone="danger" title={t.refusals[error.code]?.title ?? title} live>
    {error.message}
    {#snippet next()}
      {#if isPage(error.next) && error.next !== t.paths.customer}
        <Button tone="accent" onclick={() => onnext?.(error.next as string)}>{t.refusals[error.code]?.action ?? t.goNext}</Button>
      {:else if onretry}
        <Button onclick={onretry}>{t.refusals[error.code]?.action ?? t.retry}</Button>
      {/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet status()}
  {#if answer}
    {#if answer.customer.waiting}<Badge tone="pending">{t.status.waiting}</Badge>{:else}<Badge tone="success">{t.status.in}</Badge>{/if}
    {#if suspendedAt}<Badge tone="danger">{t.status.suspended}</Badge>{/if}
  {/if}
{/snippet}

{#snippet action()}
  {#if answer?.can_change}
    {#if suspendedAt}
      <Button tone="accent" emphasis="solid" busy={shown?.busy === "resume"} onclick={() => onresume?.()}>{shown?.busy === "resume" ? t.actions.resuming : t.actions.resume}</Button>
    {:else}
      <Button tone="danger" busy={shown?.busy === "suspend"} onclick={() => (suspending = true)}>{shown?.busy === "suspend" ? t.actions.suspending : t.actions.suspend}</Button>
    {/if}
  {/if}
{/snippet}

{#snippet help()}
  {#each t.help as line, index (index)}<p class="help">{line}</p>{/each}
{/snippet}

<PageShell title={name} summary={t.summary} {nav} {status} {action} helpLabel={t.how} {help}>
  {#if view.kind === "asking"}
    <Notice tone="info" title={t.asking.title}>
      {t.asking.body}
      {#snippet next()}
        <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- Cloud Admin's own Customers › Accounts -->
        <a class="link" href={t.paths.accounts}>{t.asking.action}</a>
      {/snippet}
    </Notice>
  {:else if view.kind === "loading"}
    <p class="note" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error, t.refusedTitle)}
  {:else if answer}
    {#if view.error}{@render refusal(view.error, t.changeRefused)}{/if}
    {#if !answer.can_change}<Notice tone="info" title={t.viewOnly.title}>{t.viewOnly.body}</Notice>{/if}
    {#if suspendedAt}<Notice tone="warning" title={t.suspended.title}>{t.suspended.body(t.time(suspendedAt))}</Notice>{/if}
    {#if view.sent}
      {@const sent = view.sent}
      <Notice tone={sent.email_error ? "warning" : "success"} title={t.sent.title(name)} live>
        <p class="lead">{sent.mailed ? t.sent.emailed(sent.email) : sent.email_error ? t.sent.emailFailed : t.sent.handOver}</p>
        {#if sent.email_error}<p class="note">{sent.email_error}</p>{/if}
        <div class="made">
          <span class="note">{t.sent.link}</span>
          <Code display="text" code={sent.link} copyLabel={t.sent.copy} copiedLabel={t.sent.copied} copyFailedLabel={t.sent.copyFailed} />
          <span class="note">{t.sent.ends(day(sent.expires_at))}</span>
          {#if !sent.mailed}
            <span class="note">{t.sent.message}</span>
            <Code display="text" code={sent.message.body} copyLabel={t.sent.copy} copiedLabel={t.sent.copied} copyFailedLabel={t.sent.copyFailed} />
          {/if}
        </div>
        {#snippet next()}{#if ondone}<Button onclick={ondone}>{t.sent.done}</Button>{/if}{/snippet}
      </Notice>
    {/if}
    {#if welcomeOffered(answer) && !view.sent}
      <div class="row"><Button busy={view.busy === "welcome"} onclick={askWelcome}>{t.actions.welcome}</Button></div>
    {/if}
    <div class="grid">
      <WhoCard {answer} />
      <PlanCard {answer} usage={view.usage} busy={view.busy === "plan"} {onplan} />
      <HoldingsCard machines={answer.machines} apps={answer.apps} />
      <NotesCard notes={answer.notes} canWrite={answer.can_change} busy={view.busy} {onnote} {ondelete} />
      <Card title={t.history.title} description={t.history.description}>
        <Timeline items={answer.events} key={(event) => String(event.seq)} label={t.history.label} tone={toneOf}>
          {#snippet item(event)}
            <span class="step"><span class="what">{t.events[event.event] ?? event.event}</span>{#if event.detail}<span class="detail">{t.details[event.detail] ?? event.detail}</span>{/if}<span class="note">{t.time(event.at)} · {event.by ? t.by(event.by) : event.actor === "hub" ? t.byService : t.by(event.actor)}</span></span>
          {/snippet}
          {#snippet empty()}<p class="note">{t.history.empty}</p>{/snippet}
        </Timeline>
      </Card>
    </div>
  {/if}
</PageShell>

<Dialog bind:open={suspending} title={t.suspend.title(name)} description={t.suspend.description} closeLabel={t.suspend.close} tone="danger">
  <form class="form" id="suspend-form" onsubmit={suspend}>
    <Field label={t.suspend.reason} hint={t.suspend.reasonHint} bind:value={reason} autocomplete="off" />
  </form>
  {#snippet actions()}
    <Button onclick={() => (suspending = false)}>{t.suspend.cancel}</Button>
    <Button type="submit" tone="danger" emphasis="solid" form="suspend-form">{t.suspend.confirm}</Button>
  {/snippet}
</Dialog>

<Dialog bind:open={welcoming} title={t.welcome.title(name)} description={t.welcome.description} closeLabel={t.welcome.close}>
  <form class="form" id="welcome-form" onsubmit={welcome}>
    <Select label={t.welcome.days} options={(answer?.welcome_days ?? []).map((n) => ({ value: String(n), label: t.welcome.dayLabel(n) }))} bind:value={days} required />
    <p class="note">{answer?.mail ? t.welcome.emailed : t.welcome.handOver}</p>
  </form>
  {#snippet actions()}
    <Button onclick={() => (welcoming = false)}>{t.welcome.cancel}</Button>
    <Button type="submit" tone="accent" emphasis="solid" form="welcome-form">{t.welcome.send}</Button>
  {/snippet}
</Dialog>

<style>
  .help {
    margin: 0 0 var(--cl-space-2xs);
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .lead {
    margin: 0 0 var(--cl-space-xs);
  }

  .link {
    color: var(--cl-color-accent-fg);
  }

  .row {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(44ch, 100%), 1fr));
    gap: var(--cl-space-s);
    align-items: start;
  }

  .made {
    display: grid;
    gap: var(--cl-space-2xs);
    min-inline-size: 0;
  }

  .step {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .what {
    font: var(--cl-type-label);
  }

  .detail {
    overflow-wrap: anywhere;
  }

  .form {
    display: grid;
    gap: var(--cl-space-s);
  }
</style>
