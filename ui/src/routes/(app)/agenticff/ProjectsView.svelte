<!-- ProjectsView: the person's projects. What needs them first (the approvals that wait, on every board), then the agents at work across their boards (who, on which ticket, and how recently each was heard from, a lapsed lease said plainly), then each board at a glance, every figure opening the tickets behind it. It draws; +page.svelte reads the hub. -->
<script lang="ts">
  import { ArrowRight, Plus } from "@lucide/svelte";
  import Visual from "#coldlight/blocks/Visual/Visual.svelte";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import Heartbeat from "#coldlight/primitives/Heartbeat/Heartbeat.svelte";
  import List from "#coldlight/primitives/List/List.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Pulse from "#coldlight/primitives/Pulse/Pulse.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import type { AgentAtWork, BoardSummary } from "../../../api/generated/agenticff.ts";
  import { content as t } from "./content.ts";
  import { agentsOf, freshnessOf, waitingOf, type ProjectsState } from "./state.ts";

  interface Props {
    view: ProjectsState;
    /** Now on the hub's clock, in ms: every "ago" is counted from it. */
    now: number;
    /** Reads the hub again after a refusal. */
    onretry?: () => void;
    /** Goes to one of the hub's pages (approvals, a new project, sign in). */
    onpage?: (path: string) => void;
  }

  let { view, now, onretry, onpage }: Props = $props();

  const answer = $derived(view.kind === "shown" ? view.answer : undefined);
  const waiting = $derived(answer ? waitingOf(answer) : 0);
  const agents = $derived(answer ? agentsOf(answer) : []);

  function heard(agent: AgentAtWork): string {
    const state = freshnessOf(agent);
    if (state === "lapsed") return t.agents.lapsed(agent.lease_expires_at === null ? undefined : t.ago(agent.lease_expires_at, now));
    if (state === "silent" || agent.heartbeat_at === null) return t.agents.silent;
    return t.agents.live(t.ago(agent.heartbeat_at, now));
  }

  const figures = (board: BoardSummary) => [
    { key: "open", label: t.boards.open, value: board.open, state: undefined },
    { key: "working", label: t.boards.working, value: board.working, state: "working" },
    { key: "blocked", label: t.boards.blocked, value: board.blocked, state: "blocked" },
    { key: "ready", label: t.boards.ready, value: board.ready, state: "ready" },
    { key: "done", label: t.boards.doneToday, value: board.done_today, state: "done" },
  ];
</script>

<main class="projects">
  <Reveal>
    <header class="head">
      <div class="words">
        <h1>{t.title}</h1>
        <p class="muted">{t.intro}</p>
      </div>
      {#if answer}
        <span title={t.updated(t.ago(answer.server_now, now))}><Pulse label={t.live} /></span>
      {/if}
    </header>
  </Reveal>

  {#if view.kind === "loading"}
    <p class="muted" role="status">{t.loading}</p>
    <div class="skeleton" aria-hidden="true">
      <div class="bone tall"></div>
      <div class="bone"></div>
      <div class="bone"></div>
    </div>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={t.refusals[view.error.code] ?? t.refusedTitle} live>
      {view.error.message}
      {#snippet next()}
        {#if view.error.code === "sign_in_required"}
          <Button tone="accent" emphasis="solid" onclick={() => onpage?.(t.paths.signIn)}>{t.signIn}</Button>
        {:else}
          <Button onclick={() => onretry?.()}>{t.retry}</Button>
        {/if}
      {/snippet}
    </Notice>
  {:else if answer && answer.boards.length === 0}
    <Card emphasis="raised">
      <div class="empty">
        <Visual kind="empty" size="medium" />
        <h2>{t.empty.title}</h2>
        <p class="muted">{t.empty.body}</p>
        <Button tone="accent" emphasis="solid" icon={Plus} onclick={() => onpage?.(t.paths.newProject)}>{t.empty.action}</Button>
      </div>
    </Card>
  {:else if answer}
    <Reveal step={1}>
      {#if waiting > 0}
        <Card title={t.waiting.title(waiting)} description={t.waiting.body} emphasis="raised" data-waiting={waiting}>
          {#snippet actions()}
            <Button tone="accent" emphasis="solid" icon={ArrowRight} iconAt="end" onclick={() => onpage?.(t.paths.approvals)}>
              {t.waiting.action}
            </Button>
          {/snippet}
        </Card>
      {:else}
        <p class="calm" role="status">{t.waiting.none}</p>
      {/if}
    </Reveal>

    <Reveal step={2}>
      <Card title={t.agents.title}>
        <List items={agents} key={(row) => `${row.board.project}/${row.agent.ticket}/${row.agent.holder}`} label={t.agents.label}>
          {#snippet item(row)}
            <div class="agent" data-holder={row.agent.holder} data-state={freshnessOf(row.agent)}>
              <Heartbeat
                who={row.agent.holder}
                state={freshnessOf(row.agent)}
                detail={heard(row.agent)}
                datetime={row.agent.heartbeat_at === null ? undefined : t.iso(row.agent.heartbeat_at)}
                title={row.agent.heartbeat_at === null ? undefined : t.exact(row.agent.heartbeat_at)}
              />
              <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own ticket page, its board and id in the query -->
              <a class="ticket" href={t.paths.ticket(row.board.project, row.agent.ticket)}>
                <span class="id">{t.ticketId(row.agent.ticket)}</span>
                <span>{row.agent.title}</span>
              </a>
              <span class="small">
                {[t.agents.onBoard(row.board.name), row.agent.anchor].filter(Boolean).join(" · ")}
              </span>
            </div>
          {/snippet}
          {#snippet empty()}
            <div class="quiet">
              <Visual kind="ai" size="small" />
              <p class="muted">{t.agents.empty}</p>
            </div>
          {/snippet}
        </List>
      </Card>
    </Reveal>

    <Reveal step={3}>
      <section class="boards" aria-labelledby="boards-title">
        <h2 id="boards-title">{t.boards.title}</h2>
        <ul class="tiles" aria-label={t.boards.label}>
          {#each answer.boards as board (board.project)}
            <li class="tile" data-project={board.project}>
              <div class="tile-head">
                <h3>
                  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own board page, its project in the query -->
                  <a class="open" href={t.paths.board(board.project)} aria-label={t.boards.openBoard(board.name)}>{board.name}</a>
                </h3>
                {#if board.updated_at !== null}
                  <time class="small" datetime={t.iso(board.updated_at)} title={t.exact(board.updated_at)}>
                    {t.updated(t.ago(board.updated_at, now))}
                  </time>
                {/if}
                {#if board.waiting_on_you > 0}
                  <Badge tone="pending">{t.boards.waiting(board.waiting_on_you)}</Badge>
                {/if}
              </div>
              <ul class="figures" aria-label={t.boards.figures(board.name)}>
                {#each figures(board) as figure (figure.key)}
                  <li>
                    <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own board page, filtered to the tickets behind this figure -->
                    <a class="figure" data-figure={figure.key} href={t.paths.board(board.project, figure.state)}>
                      <strong>{figure.value}</strong>
                      <span>{figure.label}</span>
                    </a>
                  </li>
                {/each}
              </ul>
            </li>
          {/each}
        </ul>
      </section>
    </Reveal>
  {/if}
</main>

<style>
  .projects {
    display: grid;
    gap: var(--cl-space-m);
    max-inline-size: calc(var(--cl-size-measure) * 2);
    margin-inline: auto;
    padding: var(--cl-space-m) var(--cl-space-s);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-s);
    align-items: flex-start;
    justify-content: space-between;
  }

  .words {
    display: grid;
    gap: var(--cl-space-2xs);
  }

  h1 {
    margin: 0;
    font: var(--cl-type-heading);
  }

  h2 {
    margin: 0;
    font: var(--cl-type-title);
  }

  h3 {
    margin: 0;
    font: var(--cl-type-label);
    font-size: var(--cl-step-1);
  }

  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .small {
    font: var(--cl-type-small);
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

  .bone.tall {
    block-size: var(--cl-space-3xl);
  }

  .empty {
    display: grid;
    gap: var(--cl-space-xs);
    justify-items: start;
  }

  .calm {
    margin: 0;
    padding: var(--cl-space-xs) var(--cl-space-s);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-success-subtle);
  }

  .agent {
    display: grid;
    gap: var(--cl-space-3xs);
    min-inline-size: 0;
  }

  .ticket {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs) var(--cl-space-2xs);
    align-items: center;
    min-block-size: var(--cl-size-target);
    color: var(--cl-color-fg-default);
    font: var(--cl-type-body);
    text-decoration: none;
    overflow-wrap: anywhere;
  }

  .ticket:hover {
    color: var(--cl-color-accent-fg-lit);
    text-decoration: underline;
  }

  .id {
    font: var(--cl-type-code);
    color: var(--cl-color-fg-muted);
  }

  .quiet {
    display: flex;
    gap: var(--cl-space-xs);
    align-items: center;
  }

  .boards {
    display: grid;
    gap: var(--cl-space-s);
  }

  .tiles {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 34ch), 1fr));
    gap: var(--cl-space-s);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  /* The whole tile opens its board (its heading link covers it); each figure opens its own tickets above that. */
  .tile {
    position: relative;
    display: grid;
    gap: var(--cl-space-xs);
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
    box-shadow: var(--cl-elevation-raised);
    transition: box-shadow var(--cl-duration-fast) var(--cl-easing-standard), border-color var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .tile:hover {
    border-color: var(--cl-color-accent-fg);
    box-shadow: var(--cl-elevation-lift);
  }

  .tile-head {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs) var(--cl-space-xs);
    align-items: center;
  }

  .tile-head h3 {
    flex: 1 1 100%;
  }

  .open {
    display: inline-flex;
    align-items: center;
    min-block-size: var(--cl-size-target);
    color: var(--cl-color-fg-default);
    text-decoration: none;
  }

  .open::after {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: var(--cl-radius-l);
  }

  .open:focus-visible {
    outline: none;
  }

  .open:focus-visible::after {
    outline: var(--cl-focus-width) solid var(--cl-color-border-focus);
    outline-offset: var(--cl-focus-offset);
  }

  .figures {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(9ch, 1fr));
    gap: var(--cl-space-3xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .figure {
    position: relative;
    z-index: var(--cl-layer-overlay);
    display: grid;
    align-content: center;
    min-block-size: var(--cl-size-target);
    padding: var(--cl-space-3xs) var(--cl-space-2xs);
    border-radius: var(--cl-radius-m);
    background: var(--cl-color-bg-soft);
    color: var(--cl-color-fg-default);
    text-decoration: none;
  }

  .figure:hover {
    color: var(--cl-color-accent-fg-lit);
  }

  .figure:focus-visible {
    outline: var(--cl-focus-width) solid var(--cl-color-border-focus);
    outline-offset: var(--cl-focus-offset);
  }

  .figure strong {
    font: var(--cl-type-title);
    font-variant-numeric: tabular-nums;
  }

  .figure span {
    font: var(--cl-type-small);
    color: var(--cl-color-fg-muted);
  }
</style>
