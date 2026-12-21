<!-- TicketView: one ticket's whole story, phone first. Its number, title, state and priority; what the person may do (assign it to themselves or give it back, close it and undo that while the hub allows, reopen it); the facts (who holds it and how recently they were heard from, where it runs, who made it); an approval's what, why and undo; the description as plain text; the tickets linked to it; the notes, oldest first, and a note of the person's own; and what happened to it, newest first, one step away. It draws; +page.svelte reads the hub and sends each change and note. -->
<script lang="ts">
  import { ArrowLeft, ArrowRight, CircleCheck, RotateCcw, Send, Undo2, UserMinus, UserPlus } from "@lucide/svelte";
  import type { LucideIcon } from "@lucide/svelte";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Code from "#coldlight/primitives/Code/Code.svelte";
  import Disclosure from "#coldlight/primitives/Disclosure/Disclosure.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Heartbeat from "#coldlight/primitives/Heartbeat/Heartbeat.svelte";
  import Icon from "#coldlight/primitives/Icon/Icon.svelte";
  import List from "#coldlight/primitives/List/List.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Select from "#coldlight/primitives/Select/Select.svelte";
  import type { TicketLink } from "../../../../api/generated/agenticff.ts";
  import { content as t } from "./content.ts";
  import {
    actionsOf,
    freshnessOf,
    isClosed,
    linkTone,
    NOTE_KINDS,
    noteTone,
    stateTone,
    undoLeft,
    type Busy,
    type ChangeTo,
    type NoteDraft,
    type Outcome,
    type TicketState,
  } from "./state.ts";

  interface Props {
    view: TicketState;
    /** Now on the hub's clock, in ms: every "ago" and the undo's seconds are counted from it. */
    now: number;
    /** The board the address names, for the way back and for coming back after signing in. */
    project?: string;
    /** The ticket the address names, for coming back after signing in. */
    id?: string;
    /** What is under way. */
    busy?: Busy;
    /** What the last change or note came to, when it did not simply land. */
    outcome?: Outcome;
    /** Sends a change, with the version shown (the page sends it). */
    onchange?: (to: ChangeTo) => void;
    /** Sends a note; true once the hub took it, so the composer clears. */
    onnote?: (draft: NoteDraft) => Promise<boolean> | boolean;
    onretry?: () => void;
    /** Goes to one of the hub's pages (approvals, projects, sign in). */
    onpage?: (path: string) => void;
  }

  let { view, now, project, id, busy, outcome, onchange, onnote, onretry, onpage }: Props = $props();

  const answer = $derived(view.kind === "shown" ? view.answer : undefined);
  const card = $derived(answer?.ticket.card);
  const doable = $derived(answer ? actionsOf(answer, now) : []);
  const undo = $derived(answer ? undoLeft(answer, now) : 0);
  const back = $derived((answer?.project ?? project) ? t.paths.board(answer?.project ?? project ?? "") : t.paths.projects);
  const signInPath = $derived(t.paths.signIn(project && id ? t.paths.ticket(project, id) : t.paths.projects));

  const icons: Record<ChangeTo, LucideIcon> = { assign_me: UserPlus, unassign: UserMinus, close: CircleCheck, reopen: RotateCcw, undo_close: Undo2 };

  const linkGroups = $derived(
    answer
      ? [
          { key: "depends", title: t.links.dependsOn, links: answer.depends_on, plain: "blocks" },
          { key: "dependents", title: t.links.dependents, links: answer.dependents, plain: "blocks" },
          { key: "children", title: t.links.children, links: answer.children, plain: "parent" },
        ].filter((group) => group.links.length > 0)
      : [],
  );

  let draft = $state<NoteDraft>({ kind: "note", to: "", body: "" });
  let bodyMissing = $state(false);
  const kindOptions = NOTE_KINDS.map((kind) => ({ value: kind, label: t.composer.kinds[kind] }));

  async function send(event: SubmitEvent) {
    event.preventDefault();
    if (draft.body.trim() === "") {
      bodyMissing = true;
      return;
    }
    bodyMissing = false;
    const sent = await onnote?.({ ...draft });
    if (sent) draft = { kind: "note", to: "", body: "" };
  }

  function heard(): string {
    if (!card) return "";
    const state = freshnessOf(card);
    const when = card.heartbeat_at === null ? undefined : t.ago(card.heartbeat_at, now);
    if (state === "lapsed") return t.facts.lapsed(when);
    return when === undefined ? t.facts.silent : t.facts.live(when);
  }

  const linkKind = (link: TicketLink, plain: string) => (link.kind === plain ? undefined : (t.links.kinds[link.kind] ?? t.spoken(link.kind)));
</script>

<main class="ticket">
  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own board page, its project in the query -->
  <a class="back" href={back}><Icon of={ArrowLeft} />{t.back}</a>

  {#if view.kind === "loading"}
    <h1>{t.title}</h1>
    <p class="muted" role="status">{t.loading}</p>
    <div class="skeleton" aria-hidden="true">
      <div class="bone short"></div>
      <div class="bone"></div>
      <div class="bone tall"></div>
    </div>
  {:else if view.kind === "missing"}
    <h1>{t.title}</h1>
    <Notice tone="warning" title={t.missing.title}>
      {t.missing.body}
      {#snippet next()}
        <Button interaction="go" icon={ArrowRight} iconAt="end" onclick={() => onpage?.(t.paths.projects)}>{t.missing.action}</Button>
      {/snippet}
    </Notice>
  {:else if view.kind === "refused"}
    <h1>{t.title}</h1>
    <Notice tone="danger" title={t.refusals[view.error.code] ?? t.refusedTitle} live>
      {view.error.message}
      {#snippet next()}
        {#if view.error.code === "sign_in_required"}
          <Button tone="accent" emphasis="solid" onclick={() => onpage?.(signInPath)}>{t.signIn}</Button>
        {:else if view.error.code === "unknown_board" || view.error.code === "unknown_ticket"}
          <Button interaction="go" icon={ArrowRight} iconAt="end" onclick={() => onpage?.(back)}>{t.back}</Button>
        {:else}
          <Button onclick={() => onretry?.()}>{t.retry}</Button>
        {/if}
      {/snippet}
    </Notice>
  {:else if answer && card}
    <header class="head">
      <span class="marks">
        <span class="id">{t.ticketId(card.id)}</span>
        <Badge tone={stateTone(answer)}>{t.states[card.state] ?? t.spoken(card.state)}</Badge>
        <Badge tone={card.priority === 0 ? "danger" : card.priority === 1 ? "warning" : "neutral"}>{t.priority(card.priority)}</Badge>
        {#if card.kind !== "task"}
          <Badge>{t.kinds[card.kind] ?? t.spoken(card.kind)}</Badge>
        {/if}
      </span>
      <h1>{card.title}</h1>
      {#if card.labels.length > 0}
        <span class="marks">
          {#each card.labels as label (label)}<Badge>{label}</Badge>{/each}
        </span>
      {/if}
    </header>

    {#if outcome?.kind === "conflict"}
      <Notice tone="warning" title={t.conflict.title} live>{t.conflict.body}</Notice>
    {:else if outcome?.kind === "refused" && outcome.doing === "change"}
      <Notice tone="danger" title={t.refusals[outcome.error.code] ?? t.failed.change} live>{outcome.error.message}</Notice>
    {/if}

    {#if doable.includes("undo_close")}
      <Notice tone="success" title={t.actions.closed} live>
        {t.actions.closedBody}
        {#snippet next()}
          <Button tone="accent" icon={icons.undo_close} busy={busy === "undo_close"} disabled={busy !== undefined} onclick={() => onchange?.("undo_close")}>
            {t.change("undo_close", undo)}
          </Button>
        {/snippet}
      </Notice>
    {:else if doable.length > 0}
      <div class="actions" role="group" aria-label={t.actions.label}>
        {#each doable as to (to)}
          <Button
            tone={to === "close" ? "accent" : "neutral"}
            icon={icons[to]}
            busy={busy === to}
            disabled={busy !== undefined}
            onclick={() => onchange?.(to)}
          >
            {t.change(to, undo)}
          </Button>
        {/each}
      </div>
    {:else if !answer.can_change}
      <p class="muted">{t.actions.readOnly}</p>
    {/if}

    <Card title={t.facts.label}>
      <dl class="facts">
        <div>
          <dt>{t.facts.holder}</dt>
          <dd>
            {#if card.holder !== null && !isClosed(answer)}
              <Heartbeat
                who={card.holder}
                state={freshnessOf(card)}
                detail={heard()}
                datetime={card.heartbeat_at === null ? undefined : t.iso(card.heartbeat_at)}
                title={card.heartbeat_at === null ? undefined : t.exact(card.heartbeat_at)}
              />
            {:else}
              {t.facts.nobody}
            {/if}
          </dd>
        </div>
        <div>
          <dt>{t.facts.assignee}</dt>
          <dd>{answer.ticket.assignee ?? t.facts.nobody}</dd>
        </div>
        {#if card.anchor}
          <div>
            <dt>{t.facts.anchor}</dt>
            <dd><Code code={card.anchor} display="inline" /></dd>
          </div>
        {/if}
        <div>
          <dt>{t.facts.created}</dt>
          <dd>
            <time datetime={t.iso(answer.ticket.created_at)} title={t.exact(answer.ticket.created_at)}>
              {t.facts.createdBy(answer.ticket.created_by, t.ago(answer.ticket.created_at, now))}
            </time>
          </dd>
        </div>
        {#if card.occurrences > 1}
          <div>
            <dt>{t.facts.seen}</dt>
            <dd>{t.facts.seenTimes(card.occurrences)}</dd>
          </div>
        {/if}
        {#if answer.ticket.parent}
          <div>
            <dt>{t.facts.parent}</dt>
            <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own ticket page, its board and id in the query -->
            <dd><a class="inline" href={t.paths.ticket(answer.project, answer.ticket.parent)}>{t.ticketId(answer.ticket.parent)}</a></dd>
          </div>
        {/if}
      </dl>
    </Card>

    {#if answer.ticket.approval}
      <Card title={t.approval.title} emphasis="raised">
        {#snippet actions()}
          <Button interaction="go" icon={ArrowRight} iconAt="end" onclick={() => onpage?.(t.paths.approvals)}>{t.approval.answer}</Button>
        {/snippet}
        <dl class="parts">
          <dt>{t.approval.what}</dt>
          <dd class="text">{answer.ticket.approval.what}</dd>
          <dt>{t.approval.why}</dt>
          <dd class="text">{answer.ticket.approval.why}</dd>
          <dt>{t.approval.undo}</dt>
          <dd class="text">{answer.ticket.approval.undo}</dd>
        </dl>
      </Card>
    {/if}

    <Card title={t.description.title}>
      {#if answer.ticket.description.trim() === ""}
        <p class="muted">{t.description.none}</p>
      {:else}
        <p class="text" data-description>{answer.ticket.description}</p>
      {/if}
    </Card>

    {#if linkGroups.length > 0}
      <Card title={t.links.title}>
        {#each linkGroups as group (group.key)}
          <section class="group" aria-label={group.title}>
            <h3>{group.title}</h3>
            <ul class="links" aria-label={group.title}>
              {#each group.links as link (link.id)}
                {@const kind = linkKind(link, group.plain)}
                <li>
                  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own ticket page, its board and id in the query -->
                  <a class="link" href={t.paths.ticket(answer.project, link.id)} data-link={link.id}>
                    <span class="id">{t.ticketId(link.id)}</span>
                    <span class="link-title">{link.title}</span>
                    <Badge tone={linkTone(link.state)}>{t.states[link.state] ?? t.spoken(link.state)}</Badge>
                    {#if kind}<span class="small">{kind}</span>{/if}
                  </a>
                </li>
              {/each}
            </ul>
          </section>
        {/each}
      </Card>
    {/if}

    <Card title={t.notes.title} description={t.notes.count(answer.notes.length)}>
      <List items={answer.notes} key={(note) => String(note.seq)} label={t.notes.label}>
        {#snippet item(note)}
          <article class="note" data-seq={note.seq}>
            <header class="note-head">
              <strong>{note.author}</strong>
              <Badge tone={noteTone(note.kind)}>{t.notes.kinds[note.kind] ?? t.spoken(note.kind)}</Badge>
              {#if note.to}<span class="to">{t.notes.to(note.to)}</span>{/if}
              <time class="small" datetime={t.iso(note.at)} title={t.exact(note.at)}>{t.ago(note.at, now)}</time>
            </header>
            <p class="text">{note.body}</p>
          </article>
        {/snippet}
        {#snippet empty()}
          <p class="muted">{t.notes.empty}</p>
        {/snippet}
      </List>

      {#if answer.can_change}
        <form class="composer" onsubmit={send} aria-labelledby="composer-title" novalidate>
          <h3 id="composer-title">{t.composer.title}</h3>
          <Select label={t.composer.kind} hint={t.composer.kindHint} options={kindOptions} bind:value={draft.kind} />
          <Field label={t.composer.to} hint={t.composer.toHint} autocomplete="off" bind:value={draft.to} />
          <Field
            label={t.composer.body}
            hint={t.composer.bodyHint}
            multiline
            bind:value={draft.body}
            error={bodyMissing ? t.composer.bodyMissing : undefined}
          />
          {#if outcome?.kind === "refused" && outcome.doing === "note"}
            <Notice tone="danger" title={t.refusals[outcome.error.code] ?? t.failed.note} live>{outcome.error.message}</Notice>
          {/if}
          <span class="send">
            <Button type="submit" tone="accent" emphasis="solid" icon={Send} busy={busy === "note"} disabled={busy !== undefined && busy !== "note"}>
              {t.composer.send}
            </Button>
          </span>
        </form>
      {/if}
    </Card>

    <Disclosure label={t.events.title} detail={t.events.count(answer.events.length)} surface="edged">
      <List items={answer.events} key={(event) => String(event.seq)} label={t.events.label} density="compact">
        {#snippet item(event)}
          <span class="event" data-seq={event.seq}>
            <span>{t.events.line(event.actor, t.events.actions[event.action] ?? t.spoken(event.action).toLowerCase())}</span>
            <time class="small" datetime={t.iso(event.at)} title={t.exact(event.at)}>{t.ago(event.at, now)}</time>
          </span>
        {/snippet}
        {#snippet empty()}
          <p class="muted">{t.events.none}</p>
        {/snippet}
      </List>
    </Disclosure>
  {/if}
</main>

<style>
  .ticket {
    display: grid;
    gap: var(--cl-space-s);
    max-inline-size: calc(var(--cl-size-measure) * 1.25);
    margin-inline: auto;
    padding: var(--cl-space-s) var(--cl-space-s) var(--cl-space-l);
  }

  .back {
    display: inline-flex;
    gap: var(--cl-space-3xs);
    align-items: center;
    justify-self: start;
    min-block-size: var(--cl-size-target);
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-label);
    text-decoration: none;
  }

  .back:hover {
    color: var(--cl-color-accent-fg-lit);
    text-decoration: underline;
  }

  .head {
    display: grid;
    gap: var(--cl-space-2xs);
  }

  h1 {
    margin: 0;
    font: var(--cl-type-heading);
    overflow-wrap: anywhere;
  }

  h3 {
    margin: 0;
    font: var(--cl-type-label);
  }

  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .small {
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .marks {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs);
    align-items: center;
  }

  .id {
    font: var(--cl-type-code);
    color: var(--cl-color-fg-muted);
  }

  .skeleton {
    display: grid;
    gap: var(--cl-space-s);
  }

  .bone {
    block-size: var(--cl-space-2xl);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-soft);
  }

  .bone.short {
    block-size: var(--cl-size-target);
  }

  .bone.tall {
    block-size: var(--cl-space-3xl);
  }

  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
  }

  .facts {
    display: grid;
    gap: var(--cl-space-xs);
    margin: 0;
  }

  .facts div {
    display: grid;
    grid-template-columns: minmax(10ch, auto) 1fr;
    gap: var(--cl-space-xs);
    align-items: baseline;
  }

  .facts dt,
  .parts dt {
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }

  .facts dd,
  .parts dd {
    min-inline-size: 0;
    margin: 0;
  }

  .parts {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
  }

  .parts dd + dt {
    margin-block-start: var(--cl-space-xs);
  }

  /* What a person or an agent wrote: plain text, its line breaks kept, long words broken. */
  .text {
    margin: 0;
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .inline {
    color: var(--cl-color-accent-fg);
    font: var(--cl-type-code);
  }

  .group {
    display: grid;
    gap: var(--cl-space-2xs);
  }

  .group + .group {
    margin-block-start: var(--cl-space-xs);
  }

  .links {
    display: grid;
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* Its number, its title (wrapping), its state at the end; how it is joined under the title. */
  .link {
    display: grid;
    grid-template-columns: auto 1fr auto;
    gap: var(--cl-space-3xs) var(--cl-space-2xs);
    align-items: baseline;
    min-block-size: var(--cl-size-target);
    padding: var(--cl-space-3xs) var(--cl-space-2xs);
    border-radius: var(--cl-radius-m);
    color: var(--cl-color-fg-default);
    text-decoration: none;
  }

  .link:hover {
    background: var(--cl-color-bg-soft);
    color: var(--cl-color-accent-fg-lit);
  }

  .link:focus-visible {
    outline: var(--cl-focus-width) solid var(--cl-color-border-focus);
    outline-offset: var(--cl-focus-offset);
  }

  .link-title {
    min-inline-size: 0;
    overflow-wrap: anywhere;
  }

  .link .small {
    grid-column: 2 / -1;
  }

  .note {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  .note-head {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs) var(--cl-space-2xs);
    align-items: center;
  }

  .to {
    font: var(--cl-type-small);
    color: var(--cl-color-accent-fg);
  }

  .composer {
    display: grid;
    gap: var(--cl-space-s);
    padding-block-start: var(--cl-space-s);
    border-block-start: var(--cl-line-thin) solid var(--cl-color-border-default);
  }

  .send {
    justify-self: end;
  }

  .event {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs) var(--cl-space-xs);
    justify-content: space-between;
  }
</style>
