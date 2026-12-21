<!-- ApprovalsView: what waits for the person's yes or no, on every board, phone first: each request a card, oldest first, one that changed since it was seen first of all; a decision's outcome in the place of the card it took away; then the steps approved ahead of time, board by board, and those worth approving ahead of time. A link to `#<project>-<id>` (a notification, the Asks list) scrolls to its card and lights it. It draws; +page.svelte reads the hub and acts. -->
<script lang="ts">
  import { ArrowRight, BellRing, RefreshCw } from "@lucide/svelte";
  import type { ApprovalView, StandingView } from "../../../../api/generated/agenticff.ts";
  import Visual from "#coldlight/blocks/Visual/Visual.svelte";
  import { reducedMotion } from "#coldlight/motion/springs.ts";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import Pulse from "#coldlight/primitives/Pulse/Pulse.svelte";
  import Reveal from "#coldlight/primitives/Reveal/Reveal.svelte";
  import AheadOfTime from "./AheadOfTime.svelte";
  import ApprovalCard from "./ApprovalCard.svelte";
  import { content as t } from "./content.ts";
  import { boardsOf, keyOf, ordered, placed, suggestionFor, type ApprovalsState, type Choice, type Outcome } from "./state.ts";

  interface Props {
    view: ApprovalsState;
    /** The card a link points at (`#<project>-<id>`). */
    linked?: string;
    /** The answer being sent, and for which card. */
    busy?: { key: string; choice: Choice };
    /** The step approved ahead of time being stopped, by key. */
    stopping?: string;
    /** What happened last: a decision, a stop, or the hub's refusal of one. */
    outcome?: Outcome;
    ondecide?: (approval: ApprovalView, choice: Choice) => void;
    /** The person read a changed request again. */
    onreread?: (key: string) => void;
    onstop?: (standing: StandingView) => void;
    onretry?: () => void;
    /** Opens another page (notifications, signing in). */
    onpage?: (path: string) => void;
  }

  let { view, linked, busy, stopping, outcome, ondecide, onreread, onstop, onretry, onpage }: Props = $props();

  const shown = $derived(view.kind === "shown" ? view : undefined);
  const cards = $derived(shown ? ordered(shown.answer.waiting, shown.changed) : []);
  const items = $derived(placed(cards, outcome));
  const boards = $derived(shown ? boardsOf(shown.answer) : []);
  /** The hub refused an answer to a card that still waits: said inside it. */
  const refused = $derived(outcome?.kind === "not-decided" ? outcome : undefined);
  /** A link pointed at a request that no longer waits, and nothing here says what became of it. */
  const gone = $derived(
    linked !== undefined &&
      shown !== undefined &&
      !cards.some((card) => keyOf(card) === linked) &&
      !(outcome && "key" in outcome && outcome.key === linked),
  );

  // A link's card is scrolled to once it is drawn (the list arrives after the page), and takes
  // the focus so a screen reader starts there.
  let reached: string | undefined;
  $effect(() => {
    if (!linked || !shown || reached === linked) return;
    const card = document.getElementById(linked);
    if (!card) return;
    reached = linked;
    card.scrollIntoView?.({ block: "start", behavior: reducedMotion() ? "auto" : "smooth" });
    card.focus({ preventScroll: true });
  });
</script>

<main class="approvals">
  <Reveal>
    <header class="head">
      <Visual kind="ai" size="medium" />
      <div class="words">
        <h1>{t.title}</h1>
        <p class="muted">{t.intro}</p>
      </div>
    </header>
  </Reveal>

  {#if view.kind === "loading"}
    <p class="muted" role="status">{t.loading}</p>
    <div class="bones" aria-hidden="true">
      {#each [0, 1] as bone (bone)}
        <div class="bone">
          <span class="line short"></span>
          <span class="line"></span>
          <span class="block"></span>
          <span class="line"></span>
          <span class="buttons"><span></span><span></span></span>
        </div>
      {/each}
    </div>
  {:else if view.kind === "refused"}
    <Notice tone="danger" title={t.refusals[view.error.code] ?? t.refusedTitle} live>
      {view.error.message}
      {#snippet next()}
        {#if view.kind === "refused" && view.error.next}
          {@const next = view.error.next}
          <Button tone="accent" interaction="go" icon={ArrowRight} iconAt="end" onclick={() => onpage?.(next)}>
            {t.next[view.error.code] ?? t.nextAction}
          </Button>
        {/if}
        <Button icon={RefreshCw} onclick={() => onretry?.()}>{t.retry}</Button>
      {/snippet}
    </Notice>
  {:else}
    {#if view.stale}
      <Notice tone="warning" title={t.refusals[view.stale.code] ?? t.refusedTitle}>{t.stale}</Notice>
    {/if}

    <section class="waiting" aria-labelledby="waiting-heading">
      <div class="section-head">
        <h2 id="waiting-heading">{t.waiting.heading}</h2>
        {#if cards.length > 0}
          <Pulse tone="pending" label={t.waiting.count(cards.length)} />
        {/if}
      </div>

      {#if gone}
        <Notice tone="info" title={t.waiting.gone.title}>{t.waiting.gone.body}</Notice>
      {/if}

      {#if items.length > 0}
        <div class="cards" role="list" aria-label={t.waiting.list}>
          {#each items as item (item.key)}
            <div class="place" role="listitem">
              {#if item.kind === "card"}
                <ApprovalCard
                  approval={item.approval}
                  now={view.answer.server_now}
                  changed={view.changed.includes(item.key)}
                  linked={item.key === linked}
                  suggestion={suggestionFor(item.approval, view.answer.suggestions)}
                  busy={busy?.key === item.key ? busy.choice : undefined}
                  refusal={refused?.key === item.key ? refused.error : undefined}
                  ondecide={(choice) => ondecide?.(item.approval, choice)}
                  onreread={() => onreread?.(item.key)}
                />
              {:else if item.outcome.kind === "decided"}
                <div class="said">
                  <Notice tone="success" title={t.decided[item.outcome.choice]} live>{item.outcome.title}</Notice>
                </div>
              {:else if item.outcome.kind === "not-decided"}
                <div class="said">
                  <Notice tone="danger" title={t.refusals[item.outcome.error.code] ?? t.notDecided} live>
                    <span class="which">{item.outcome.title}</span>
                    {item.outcome.error.message}
                  </Notice>
                </div>
              {/if}
            </div>
          {/each}
        </div>
      {/if}

      {#if cards.length === 0}
        <div class="empty">
          <Visual kind="empty" size="large" />
          <h3>{t.empty.title}</h3>
          <p class="muted">{t.empty.body}</p>
          <Button interaction="go" icon={BellRing} onclick={() => onpage?.(t.empty.path)}>{t.empty.action}</Button>
        </div>
      {/if}
    </section>

    <AheadOfTime {boards} now={view.answer.server_now} {stopping} {outcome} {onstop} />
  {/if}
</main>

<style>
  .approvals {
    display: grid;
    gap: var(--cl-space-l);
    max-inline-size: var(--cl-size-measure);
    margin-inline: auto;
    padding: var(--cl-space-l) var(--cl-space-s);
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-s);
  }

  /* Beside the picture on a wide screen, under it on a phone. */
  .words {
    display: grid;
    flex: 1 1 36ch;
    gap: var(--cl-space-2xs);
  }

  h1 {
    margin: 0;
    font: var(--cl-type-heading);
  }

  h2,
  h3 {
    margin: 0;
    font: var(--cl-type-title);
  }

  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .waiting {
    display: grid;
    gap: var(--cl-space-s);
  }

  .section-head {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--cl-space-2xs) var(--cl-space-s);
  }

  .cards {
    display: grid;
    gap: var(--cl-space-m);
  }

  .place {
    min-inline-size: 0;
  }

  /* A decision's outcome rises into the place of the card it took away; still under reduced
     motion, where every duration is 0. */
  .said {
    animation-name: arrive;
    animation-duration: var(--cl-duration-normal);
    animation-timing-function: var(--cl-easing-standard);
  }

  @keyframes arrive {
    from {
      opacity: 0;
      translate: 0 var(--cl-space-2xs);
    }
  }

  .which {
    display: block;
    font: var(--cl-type-label);
    overflow-wrap: anywhere;
  }

  .empty {
    display: grid;
    justify-items: center;
    gap: var(--cl-space-xs);
    padding: var(--cl-space-m) var(--cl-space-s);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-soft);
    text-align: center;
  }

  /* While reading: the cards' own shape, so nothing moves when they arrive. */
  .bones {
    display: grid;
    gap: var(--cl-space-m);
  }

  .bone {
    display: grid;
    gap: var(--cl-space-xs);
    padding: var(--cl-space-s);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-l);
    background: var(--cl-color-bg-surface);
  }

  .bone span {
    display: block;
    border-radius: var(--cl-radius-s);
    background: var(--cl-color-bg-soft);
  }

  .bone .line {
    block-size: var(--cl-space-s);
  }

  .bone .short {
    inline-size: 40%;
  }

  .bone .block {
    block-size: var(--cl-space-xl);
  }

  .bone .buttons {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--cl-space-xs);
    background: none;
  }

  .bone .buttons span {
    block-size: var(--cl-size-target);
    border-radius: var(--cl-radius-m);
  }
</style>
