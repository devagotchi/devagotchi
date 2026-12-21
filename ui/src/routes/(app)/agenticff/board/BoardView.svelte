<!-- BoardView: one board, phone first. Its approvals that wait, a search by number, title or label, the board's states as chips with their counts (All, Working, Ready, Blocked, Done), and one list of ticket cards: each with its number, title, priority and labels, who holds it and how recently they were heard from, what it waits on, and how often the same failure was seen. A card opens its ticket. It draws; +page.svelte reads the hub and keeps the chosen state and search in the address. -->
<script lang="ts">
  import { ArrowLeft, ArrowRight } from "@lucide/svelte";
  import Visual from "#coldlight/blocks/Visual/Visual.svelte";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Field from "#coldlight/primitives/Field/Field.svelte";
  import Heartbeat from "#coldlight/primitives/Heartbeat/Heartbeat.svelte";
  import Icon from "#coldlight/primitives/Icon/Icon.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Pulse from "#coldlight/primitives/Pulse/Pulse.svelte";
  import Switch from "#coldlight/primitives/Switch/Switch.svelte";
  import Tabs from "#coldlight/primitives/Tabs/Tabs.svelte";
  import type { TicketCard } from "../../../../api/generated/agenticff.ts";
  import { content as t } from "./content.ts";
  import { BUCKETS, bucketOf, bucketTone, countsOf, freshnessOf, isBucket, priorityTone, ticketsIn, type BoardState, type Bucket } from "./state.ts";

  interface Props {
    view: BoardState;
    /** Now on the hub's clock, in ms: every "ago" is counted from it. */
    now: number;
    /** The board the address names, for coming back after signing in. */
    project?: string;
    /** The chosen state. Bindable. */
    filter?: Bucket;
    /** What the search holds. Bindable. */
    search?: string;
    onretry?: () => void;
    /** Goes to one of the hub's pages (approvals, projects, sign in). */
    onpage?: (path: string) => void;
  }

  let { view, now, project, filter = $bindable("all"), search = $bindable(""), onretry, onpage }: Props = $props();

  const answer = $derived(view.kind === "shown" ? view.answer : undefined);
  /** Only the tickets the person holds. */
  let mine = $state(false);
  const you = $derived(mine ? answer?.you : undefined);
  const counts = $derived(countsOf(answer?.tickets ?? [], search, you));
  const tabs = $derived(BUCKETS.map((bucket) => ({ id: bucket, label: t.buckets.tab(t.buckets.names[bucket], counts[bucket]) })));

  /** The tab chosen, as the board's state: Tabs speak in strings. */
  function choose(id: string | undefined) {
    if (isBucket(id)) filter = id;
  }

  function heard(card: TicketCard): string {
    const state = freshnessOf(card);
    const when = card.heartbeat_at === null ? undefined : t.ago(card.heartbeat_at, now);
    if (state === "lapsed") return t.card.lapsed(when);
    return when === undefined ? t.card.silent : t.card.live(when);
  }

  const signInPath = $derived(t.paths.signIn(project ? t.paths.board(project) : t.paths.projects));
</script>

<main class="board">
  <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own projects page -->
  <a class="back" href={t.paths.projects}><Icon of={ArrowLeft} />{t.back}</a>

  {#if view.kind === "loading"}
    <h1>{t.title}</h1>
    <p class="muted" role="status">{t.loading}</p>
    <div class="skeleton" aria-hidden="true">
      <div class="bone short"></div>
      <div class="bone"></div>
      <div class="bone"></div>
      <div class="bone"></div>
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
        {:else if view.error.code === "unknown_board"}
          <Button interaction="go" icon={ArrowRight} iconAt="end" onclick={() => onpage?.(t.paths.projects)}>{t.missing.action}</Button>
        {:else}
          <Button onclick={() => onretry?.()}>{t.retry}</Button>
        {/if}
      {/snippet}
    </Notice>
  {:else if answer}
    <header class="head">
      <h1>{answer.board.name}</h1>
      <span title={t.updated(t.ago(answer.server_now, now))}><Pulse label={t.live} /></span>
    </header>

    {#if answer.board.waiting_on_you > 0}
      <Notice tone="warning" title={t.waiting.title(answer.board.waiting_on_you)}>
        {t.waiting.body}
        {#snippet next()}
          <Button tone="accent" emphasis="solid" icon={ArrowRight} iconAt="end" onclick={() => onpage?.(t.paths.approvals)}>{t.waiting.action}</Button>
        {/snippet}
      </Notice>
    {/if}

    <Field label={t.search.label} hint={t.search.hint} type="search" autocomplete="off" bind:value={search} />
    <Switch label={t.mine.label} hint={t.mine.hint} bind:checked={mine} />

    <Tabs label={t.buckets.label} {tabs} bind:selected={() => filter, choose}>
      {#snippet panel(id)}
        {@const bucket = isBucket(id) ? id : "all"}
        {@const cards = ticketsIn(answer.tickets, bucket, search, you)}
        {#if cards.length > 0}
          <ul class="cards" aria-label={t.buckets.list(t.buckets.names[bucket])}>
            {#each cards as card (card.id)}
              {@const state = bucketOf(card)}
              <li>
                <!-- eslint-disable-next-line svelte/no-navigation-without-resolve -- the app's own ticket page, its board and id in the query -->
                <a class="card" href={t.paths.ticket(answer.board.project, card.id)} data-ticket={card.id} data-bucket={state}>
                  <span class="marks">
                    <span class="id">{t.ticketId(card.id)}</span>
                    <span title={t.card.priorityLabel(card.priority)}><Badge tone={priorityTone(card.priority)}>{t.card.priority(card.priority)}</Badge></span>
                    {#if bucket === "all"}
                      <Badge tone={bucketTone[state]}>{t.buckets.names[state]}</Badge>
                    {/if}
                    {#if card.kind !== "task"}
                      <Badge>{t.card.kinds[card.kind] ?? card.kind}</Badge>
                    {/if}
                    {#if card.occurrences > 1}
                      <Badge tone="warning">{t.card.seen(card.occurrences)}</Badge>
                    {/if}
                  </span>
                  <strong class="title">{card.title}</strong>
                  {#if card.labels.length > 0}
                    <span class="labels">
                      {#each card.labels as label (label)}<Badge>{label}</Badge>{/each}
                    </span>
                  {/if}
                  {#if card.holder !== null && card.closed_at === null}
                    <Heartbeat
                      who={card.holder}
                      state={freshnessOf(card)}
                      detail={heard(card)}
                      datetime={card.heartbeat_at === null ? undefined : t.iso(card.heartbeat_at)}
                    />
                  {/if}
                  {#if card.blocked_by.length > 0 && card.closed_at === null}
                    <span class="waits">{t.card.blockedBy(card.blocked_by)}</span>
                  {/if}
                  {#if card.closed_at !== null}
                    <time class="small" datetime={t.iso(card.closed_at)} title={t.exact(card.closed_at)}>{t.card.closed(t.ago(card.closed_at, now))}</time>
                  {:else}
                    <time class="small" datetime={t.iso(card.updated_at)} title={t.exact(card.updated_at)}>{t.card.changed(t.ago(card.updated_at, now))}</time>
                  {/if}
                </a>
              </li>
            {/each}
          </ul>
        {:else if search.trim() !== ""}
          <div class="nothing">
            <p class="muted">{t.search.nothing(search.trim())}</p>
            <Button emphasis="quiet" onclick={() => (search = "")}>{t.search.clear}</Button>
          </div>
        {:else}
          <div class="nothing">
            <Visual kind="empty" size="small" />
            <p class="muted">{t.buckets.empty[bucket]}</p>
          </div>
        {/if}
      {/snippet}
    </Tabs>
  {/if}
</main>

<style>
  .board {
    display: grid;
    gap: var(--cl-space-s);
    max-inline-size: calc(var(--cl-size-measure) * 2);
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
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: center;
    justify-content: space-between;
  }

  h1 {
    margin: 0;
    font: var(--cl-type-heading);
    overflow-wrap: anywhere;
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
    block-size: var(--cl-space-3xl);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-soft);
  }

  .bone.short {
    block-size: var(--cl-size-target);
  }

  /* One column on a phone; as many as fit on a wider screen. */
  .cards {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(min(100%, 36ch), 1fr));
    gap: var(--cl-space-xs);
    margin: 0;
    padding: 0;
    list-style: none;
  }

  .card {
    display: grid;
    gap: var(--cl-space-2xs);
    block-size: 100%;
    min-block-size: var(--cl-size-target);
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
    box-shadow: var(--cl-elevation-raised);
    color: var(--cl-color-fg-default);
    text-decoration: none;
    transition: box-shadow var(--cl-duration-fast) var(--cl-easing-standard), border-color var(--cl-duration-fast) var(--cl-easing-standard);
  }

  .card:hover {
    border-color: var(--cl-color-accent-fg);
    box-shadow: var(--cl-elevation-lift);
  }

  .card:focus-visible {
    outline: var(--cl-focus-width) solid var(--cl-color-border-focus);
    outline-offset: var(--cl-focus-offset);
  }

  .marks,
  .labels {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs);
    align-items: center;
  }

  .id {
    font: var(--cl-type-code);
    color: var(--cl-color-fg-muted);
  }

  .title {
    font: var(--cl-type-label);
    font-size: var(--cl-step-0);
    line-height: var(--cl-leading-normal);
    overflow-wrap: anywhere;
  }

  .card[data-bucket="done"] .title {
    color: var(--cl-color-fg-muted);
  }

  .waits {
    font: var(--cl-type-small);
    color: var(--cl-color-warning-fg);
  }

  .nothing {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-xs);
    align-items: center;
    padding: var(--cl-space-s);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-soft);
  }
</style>
