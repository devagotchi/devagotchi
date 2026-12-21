<!-- AheadOfTime: the exact steps the person approved ahead of time, board by board: what each runs, when it was given and by whom, when it ends, and Stop, which ends it at once and is safe (the agent asks again the next time). Under them, the steps the person keeps approving and never denies, with how to approve one ahead of time. It draws; the page stops. -->
<script lang="ts">
  import { CircleStop } from "@lucide/svelte";
  import type { StandingView } from "../../../../api/generated/agenticff.ts";
  import Badge from "#coldlight/primitives/Badge/Badge.svelte";
  import Button from "#coldlight/primitives/Button/Button.svelte";
  import Card from "#coldlight/primitives/Card/Card.svelte";
  import List from "#coldlight/primitives/List/List.svelte";
  import Notice from "#coldlight/primitives/Notice/Notice.svelte";
  import { content as t } from "./content.ts";
  import { keyOf, type Board, type Outcome } from "./state.ts";

  interface Props {
    boards: Board[];
    /** The hub's clock when the list was read, in milliseconds. */
    now: number;
    /** The step being stopped, by key. */
    stopping?: string;
    outcome?: Outcome;
    onstop?: (standing: StandingView) => void;
  }

  let { boards, now, stopping, outcome, onstop }: Props = $props();

  /** What happened to a step approved ahead of time, when it did. */
  const stop = $derived(outcome?.kind === "stopped" || outcome?.kind === "not-stopped" ? outcome : undefined);
  /** Its board is gone from the list (its last step stopped): it is said above the boards. */
  const orphan = $derived(stop !== undefined && !boards.some((board) => board.project === stop.project));
  /** Under a day left: it ends soon. */
  const DAY = 24 * 60 * 60 * 1000;
  const id = (standing: StandingView) => `standing-${keyOf(standing)}`;
</script>

{#snippet said()}
  {#if stop?.kind === "stopped"}
    <Notice tone="success" title={t.ahead.stopped} live><code class="said">{stop.what}</code></Notice>
  {:else if stop?.kind === "not-stopped"}
    <Notice tone="danger" title={t.refusals[stop.error.code] ?? t.ahead.notStopped} live>{stop.error.message}</Notice>
  {/if}
{/snippet}

<section class="ahead" aria-labelledby="ahead-heading">
  <div class="intro">
    <h2 id="ahead-heading">{t.ahead.heading}</h2>
    <p class="muted">{t.ahead.intro}</p>
  </div>
  {#if orphan}
    {@render said()}
  {/if}
  {#if boards.length === 0}
    <p class="muted">{t.ahead.none}</p>
  {/if}
  {#each boards as board (board.project)}
    <Card title={t.ahead.board(board.project)} headingLevel={3}>
      <div class="board">
        {#if stop && stop.project === board.project}
          {@render said()}
        {/if}
        {#if board.standing.length > 0}
          <List items={board.standing} key={keyOf} label={t.ahead.list(board.project)}>
            {#snippet item(standing)}
              <div class="row" id={id(standing)}>
                <div class="words">
                  <span><Badge tone="success">{t.ahead.kind(standing.kind, standing.target)}</Badge></span>
                  <pre class="step" id={`${id(standing)}-what`}><code>{standing.what}</code></pre>
                  <p class="meta">
                    <time datetime={new Date(standing.granted_at).toISOString()} title={t.exact(standing.granted_at)}>
                      {t.ahead.granted(standing.granted_at, now, standing.granted_by)}
                    </time>
                    <time datetime={new Date(standing.expires_at).toISOString()} title={t.exact(standing.expires_at)} data-soon={standing.expires_at - now < DAY || undefined}>
                      {t.ahead.ends(standing.expires_at, now)}
                    </time>
                  </p>
                </div>
                <Button
                  tone="danger"
                  emphasis="quiet"
                  icon={CircleStop}
                  busy={stopping === keyOf(standing)}
                  disabled={stopping !== undefined}
                  aria-describedby={`${id(standing)}-what`}
                  onclick={() => onstop?.(standing)}
                >
                  {t.ahead.stop}
                </Button>
              </div>
            {/snippet}
          </List>
        {/if}
        {#if board.suggestions.length > 0}
          <div class="worth">
            <h4>{t.ahead.worth.heading}</h4>
            <p class="muted">{t.ahead.worth.body}</p>
            <List
              items={board.suggestions}
              key={(suggestion) => `${suggestion.kind} ${suggestion.target ?? ""} ${suggestion.what}`}
              label={t.ahead.worth.list(board.project)}
              density="compact"
            >
              {#snippet item(suggestion)}
                <div class="words">
                  <span><Badge tone="accent">{t.ahead.kind(suggestion.kind, suggestion.target)}</Badge></span>
                  <pre class="step"><code>{suggestion.what}</code></pre>
                  <p class="meta">{t.ahead.worth.kept(suggestion.approved)}</p>
                </div>
              {/snippet}
            </List>
          </div>
        {/if}
      </div>
    </Card>
  {/each}
</section>

<style>
  .ahead {
    display: grid;
    gap: var(--cl-space-s);
  }

  .intro {
    display: grid;
    gap: var(--cl-space-3xs);
  }

  h2 {
    margin: 0;
    font: var(--cl-type-title);
  }

  h4 {
    margin: 0;
    font: var(--cl-type-label);
  }

  .muted {
    margin: 0;
    color: var(--cl-color-fg-muted);
  }

  .board,
  .worth {
    display: grid;
    gap: var(--cl-space-xs);
    min-inline-size: 0;
  }

  /* A step and its Stop: side by side when they fit, Stop under it on a narrow phone. */
  .row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--cl-space-xs);
  }

  .words {
    display: grid;
    flex: 1 1 24ch;
    gap: var(--cl-space-3xs);
    justify-items: start;
    min-inline-size: 0;
  }

  /* The exact step, whole: it wraps on a phone, never cut short. */
  .step {
    justify-self: stretch;
    margin: 0;
    padding: var(--cl-space-2xs) var(--cl-space-xs);
    border: var(--cl-line-thin) solid var(--cl-color-border-default);
    border-radius: var(--cl-radius-s);
    background: var(--cl-color-bg-soft);
    font: var(--cl-type-code);
    white-space: pre-wrap;
    overflow-wrap: anywhere;
  }

  .step code,
  .said {
    font: var(--cl-type-code);
    overflow-wrap: anywhere;
  }

  .meta {
    display: flex;
    flex-wrap: wrap;
    gap: var(--cl-space-3xs) var(--cl-space-xs);
    margin: 0;
    color: var(--cl-color-fg-muted);
    font: var(--cl-type-small);
  }

  .meta [data-soon] {
    color: var(--cl-color-warning-fg);
  }
</style>
