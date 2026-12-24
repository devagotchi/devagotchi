<!-- RequestsView: Cloud Admin › Requests › Talk to an expert (POA&M 317). What the site's visitors asked for, the longest waiting first: who they are, how to write to them, what kind of help and what they wrote, and the answer under each (by email from here when the service sends mail, else noted after writing from one's own email) or Close without answering; then what was answered and closed, with who did it and when. Says when the service sends no mail, or tells nobody of new requests. Staff without requests:answer only read. Draws only: +page.svelte calls the engine. -->
<script lang="ts">
  import type { ApiError } from "../../../../../api/call.ts";
  import type { ExpertRequest } from "../../../../../api/generated/feedback.ts";
  import PageShell from "#coldlight/patterns/PageShell/PageShell.svelte";
  import type { PageNav } from "#coldlight/patterns/PageShell/PageShell.variants.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import AnswerForm from "./AnswerForm.svelte";
  import { content as t } from "./content.ts";
  import { settled, waiting, when, writeTo, type Draft, type RequestsState } from "./state.ts";

  interface Props {
    view: RequestsState;
    nav?: PageNav;
    onanswer?: (id: string, draft: Draft) => void;
    onclose?: (id: string) => void;
    onretry?: () => void;
  }

  let { view, nav, onanswer, onclose, onretry }: Props = $props();

  const shown = $derived(view.kind === "shown" ? view.requests : undefined);
  const open = $derived(waiting(shown?.requests ?? []));
  const done = $derived(settled(shown?.requests ?? []));
  const tone = (status: string) => (status === "new" ? "pending" : status === "answered" ? "success" : "neutral");

  function settledBy(request: ExpertRequest) {
    const who = request.answered_by ?? t.reply.someone;
    const at = when(request.answered_at ?? request.asked_at);
    if (request.status === "closed") return t.reply.closed(who, at);
    return request.mailed ? t.reply.mailed(who, at) : t.reply.noted(who, at);
  }
</script>

{#snippet refusal(error: ApiError, title: string)}
  <Notice tone="danger" title={t.refusals[error.code] ?? title} live>
    {error.message}
    {#snippet next()}
      {#if onretry}<Button onclick={onretry}>{t.retry}</Button>{/if}
    {/snippet}
  </Notice>
{/snippet}

{#snippet facts(request: ExpertRequest)}
  <dl class="facts">
    <div>
      <dt>{t.email}</dt>
      <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- a new email to the visitor, not a page -->
      <dd><a class="way" href={writeTo(request, t.writeSubject)}>{request.email}</a></dd>
    </div>
    {#if request.company}
      <div><dt>{t.company}</dt><dd>{request.company}</dd></div>
    {/if}
    {#if request.builds}
      <div><dt>{t.builds}</dt><dd>{request.builds}</dd></div>
    {/if}
  </dl>
  <p class="label">{t.wrote}</p>
  <p class="words">{request.message}</p>
{/snippet}

{#snippet status()}
  {#if shown}
    <Badge tone={open.length > 0 ? "pending" : "neutral"}>{open.length > 0 ? t.waitingBadge(open.length) : t.noneWaiting}</Badge>
  {/if}
{/snippet}

<PageShell title={t.title} summary={t.summary} {nav} {status}>
  {#if view.kind === "loading"}
    <p class="note" role="status">{t.loading}</p>
  {:else if view.kind === "refused"}
    {@render refusal(view.error, t.refusedTitle)}
  {:else}
    {#if view.error}
      {@render refusal(view.error, t.changeRefused)}
    {/if}
    {#if view.recorded}
      <Notice tone="success" title={t.done} live>{view.recorded}</Notice>
    {/if}
    {#if !view.requests.mail}
      <Notice tone="info" title={t.mail.off.title}>{t.mail.off.body}</Notice>
    {:else if !view.requests.notifies}
      <Notice tone="info" title={t.mail.unheard.title}>{t.mail.unheard.body}</Notice>
    {/if}
    {#if !view.requests.can_answer}
      <Notice tone="info" title={t.readOnly} />
    {/if}

    <section class="group" aria-labelledby="waiting-title">
      <h2 class="group-title" id="waiting-title">{t.waiting.title}</h2>
      {#if open.length === 0}
        <Notice tone="info" title={t.waiting.empty.title}>{t.waiting.empty.body}</Notice>
      {:else}
        <p class="note">{t.waiting.caption}</p>
        <ul class="list">
          {#each open as request (request.id)}
            <li>
              <Card title={request.name} headingLevel={3} description={t.asked(when(request.asked_at))}>
                {#snippet actions()}
                  <Badge tone="pending">{t.kinds[request.kind] ?? request.kind}</Badge>
                {/snippet}
                {@render facts(request)}
                {#if view.requests.can_answer}
                  <AnswerForm {request} mail={view.requests.mail} busy={view.busy === request.id} {onanswer} {onclose} />
                {/if}
              </Card>
            </li>
          {/each}
        </ul>
      {/if}
    </section>

    <section class="group" aria-labelledby="settled-title">
      <h2 class="group-title" id="settled-title">{t.settled.title}</h2>
      {#if done.length === 0}
        <p class="note">{t.settled.empty}</p>
      {:else}
        <ul class="list">
          {#each done as request (request.id)}
            <li>
              <Card title={request.name} headingLevel={3} description={t.asked(when(request.asked_at))}>
                {#snippet actions()}
                  <Badge tone={tone(request.status)}>{t.states[request.status] ?? request.status}</Badge>
                  <Badge tone="neutral">{t.kinds[request.kind] ?? request.kind}</Badge>
                {/snippet}
                {@render facts(request)}
                <p class="label">{settledBy(request)}</p>
                {#if request.reply}<p class="words reply">{request.reply}</p>{/if}
              </Card>
            </li>
          {/each}
        </ul>
      {/if}
    </section>
  {/if}
</PageShell>

<style>
  .group {
    display: grid;
    gap: var(--cl-space-s);
  }

  .group-title {
    margin: 0;
    font: var(--cl-type-title);
  }

  .list {
    display: grid;
    gap: var(--cl-space-s);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .facts {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(100%, 24ch), 1fr));
    gap: var(--cl-space-xs) var(--cl-space-s);
    margin: 0;
  }

  .facts dt,
  .label {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .facts dd {
    margin: 0;
    overflow-wrap: anywhere;
  }

  .way {
    color: var(--cl-color-accent-fg);
    font-weight: var(--cl-weight-medium);
  }

  .label {
    margin-block-start: var(--cl-space-s);
  }

  .words {
    margin: var(--cl-space-3xs) 0 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .reply {
    padding-inline-start: var(--cl-space-s);
    border-inline-start: var(--cl-line-thick) solid var(--cl-color-border-default);
  }

  .note {
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }
</style>
